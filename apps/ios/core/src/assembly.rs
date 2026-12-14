//! 装配 Engine：主词库（mmap）、学习数据、释义表、英文词表、Emoji、含章·章句三元模型、常用语。

use std::path::{Path, PathBuf};
use std::time::Instant;

use qingjian_core::{EmojiTable, Engine, Language, Translator};
use qingjian_dictionary::{Dictionary, WordList};
use qingjian_learning::{FrequencyLearner, PhraseBook, UsageStats, VocabularyBook};
use qingjian_lm::LanguageModelFiles;
use qingjian_translate::{Glossary, LayeredTranslator, PersonalGlossary, downloaded_glossary};

use crate::error::IosError;
use crate::store::downloads::downloads_dir;

pub fn assemble(data_dir: &Path, user_dir: &Path) -> Result<Engine, IosError> {
    let started = Instant::now();
    let dictionary = Dictionary::from_path(packed_or_tsv(data_dir, "dict"))?;
    let learner = load_learner(user_dir);
    tracing::info!(
        entries = dictionary.len(),
        learned = learner.len(),
        dictionary_ms = started.elapsed().as_millis(),
        "dictionary and learning data loaded"
    );
    let mut engine = Engine::new(dictionary)
        .with_learner(Box::new(learner))
        .with_usage_meter(Box::new(UsageStats::open(user_dir)))
        .with_vocabulary_tracker(Box::new(VocabularyBook::open(
            user_dir.join("user-vocab.tsv"),
        )));

    let english_glossary = glossary_path(data_dir, user_dir, Language::Chinese);
    if english_glossary.is_file() {
        match Glossary::from_path(Language::Chinese, &english_glossary) {
            Ok(glossary) => engine = engine.with_english_translator(Box::new(glossary)),
            Err(error) => tracing::warn!(%error, "english-chinese glossary failed to load"),
        }
    }
    let english = packed_or_tsv(data_dir, "english");
    if english.is_file() {
        match WordList::from_path(&english) {
            Ok(words) => engine = engine.with_english(words),
            Err(error) => tracing::warn!(%error, "english word list failed to load"),
        }
    }
    if let Some(table) = load_emoji(data_dir) {
        engine = engine.with_emoji(table);
    }
    if let Some(files) =
        LanguageModelFiles::find_lite(data_dir).or_else(|| LanguageModelFiles::find(data_dir))
    {
        let started = Instant::now();
        match files.load() {
            Ok(model) => {
                let meta = model.metadata();
                tracing::info!(
                    name = meta.map_or("raw", |m| m.name.as_str()),
                    version = meta.map_or("raw", |m| m.version.as_str()),
                    load_ms = started.elapsed().as_millis(),
                    "trigram language model loaded"
                );
                engine = engine.with_language_model(Box::new(model));
            }
            Err(error) => {
                tracing::warn!(%error, "language model failed to load, using word frequencies for sentences");
            }
        }
    }
    load_phrases(&mut engine, user_dir);
    Ok(engine)
}

pub fn assemble_translation(
    data_dir: &Path,
    user_dir: &Path,
    language: Option<Language>,
) -> Result<Engine, IosError> {
    let mut engine = Engine::new(Dictionary::from_path(packed_or_tsv(data_dir, "dict"))?);
    if let Some(translator) =
        language.and_then(|language| load_translator(data_dir, user_dir, language))
    {
        engine.set_translator(translator);
    }
    Ok(engine)
}

pub(crate) fn load_phrases(engine: &mut Engine, user_dir: &Path) {
    if let Err(error) = engine.set_custom_phrases(PhraseBook::open(user_dir).custom_phrases()) {
        tracing::warn!(%error, "failed to attach custom phrases");
    }
}

pub(crate) fn load_translator(
    data_dir: &Path,
    user_dir: &Path,
    language: Language,
) -> Option<Box<dyn Translator>> {
    let path = glossary_path(data_dir, user_dir, language);
    if !path.is_file() {
        tracing::warn!(language = language.code(), "missing glossary for language");
        return None;
    }
    match Glossary::from_path(language, &path) {
        Ok(bundled) => {
            let personal = PersonalGlossary::open(
                language,
                user_dir.join(format!("user-glossary-{}.tsv", language.code())),
            );
            Some(Box::new(LayeredTranslator::new(bundled, personal)))
        }
        Err(error) => {
            tracing::warn!(%error, language = language.code(), "glossary failed to load");
            None
        }
    }
}

pub fn has_glossary(data_dir: &Path, user_dir: &Path, language: &str) -> bool {
    crate::options::learning_language(language)
        .is_some_and(|language| glossary_path(data_dir, user_dir, language).is_file())
}

pub(crate) fn glossary_path(data_dir: &Path, user_dir: &Path, language: Language) -> PathBuf {
    let downloaded = downloaded_glossary(&downloads_dir(user_dir), language);
    if downloaded.is_file() {
        downloaded
    } else {
        packed_or_tsv(data_dir, &format!("glossary-{}", language.code()))
    }
}

fn packed_or_tsv(data_dir: &Path, stem: &str) -> PathBuf {
    let packed = data_dir.join(format!("{stem}.qj"));
    if packed.is_file() {
        packed
    } else {
        data_dir.join(format!("{stem}.tsv"))
    }
}

fn load_learner(user_dir: &Path) -> FrequencyLearner {
    let path = user_dir.join("user.tsv");
    match FrequencyLearner::from_path(&path) {
        Ok(learner) => learner,
        Err(error) => {
            tracing::error!(path = %path.display(), %error, "failed to read user learning data, falling back to memory");
            FrequencyLearner::default()
        }
    }
}

fn load_emoji(data_dir: &Path) -> Option<EmojiTable> {
    let mut merged: Option<EmojiTable> = None;
    for name in ["emoji-zh.tsv", "emoji-en.tsv"] {
        let path = data_dir.join(name);
        if !path.is_file() {
            continue;
        }
        match EmojiTable::from_path(&path) {
            Ok(table) => match &mut merged {
                Some(all) => all.merge(table),
                None => merged = Some(table),
            },
            Err(error) => {
                tracing::warn!(%error, path = %path.display(), "emoji table failed to load")
            }
        }
    }
    merged
}
