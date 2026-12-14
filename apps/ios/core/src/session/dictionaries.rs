use std::path::Path;
use std::time::SystemTime;

use qingjian_dictionary::{Dictionary, GENERAL_DICTIONARY};

use super::Session;
use crate::options::InputOptions;
use crate::store::dictionaries::{domains_dir, files, mine};

pub(super) type Mounted = (std::path::PathBuf, Option<SystemTime>, u64);

impl Session {
    pub(super) fn sync_dictionaries(&mut self, options: &InputOptions) {
        let domains = files(&domains_dir(&self.data_dir))
            .into_iter()
            .filter(|(id, _)| {
                if id == GENERAL_DICTIONARY {
                    !options.disabled_dictionaries.iter().any(|d| d == id)
                } else {
                    options.domains.iter().any(|d| d == id)
                }
            });
        let imported = mine(&self.user_dir)
            .into_iter()
            .filter(|(id, _)| !options.disabled_dictionaries.iter().any(|d| d == id));
        let wanted: Vec<Mounted> = domains
            .chain(imported)
            .map(|(_, path)| mounted(path))
            .collect();
        if wanted == self.dictionaries {
            return;
        }
        let loaded: Vec<Dictionary> = wanted
            .iter()
            .filter_map(|(path, ..)| {
                let mut dictionary = open(path)?;
                let general = path.file_stem().is_some_and(|s| s == GENERAL_DICTIONARY);
                dictionary.set_secondary(general);
                Some(dictionary)
            })
            .collect();
        tracing::info!(count = loaded.len(), "extra dictionaries mounted");
        self.engine.set_extra_dictionaries(loaded);
        self.engine.set_blocked_words(options.blocked.clone());
        self.dictionaries = wanted;
    }
}

pub(super) fn mounted(path: std::path::PathBuf) -> Mounted {
    let metadata = std::fs::metadata(&path).ok();
    let modified = metadata.as_ref().and_then(|m| m.modified().ok());
    let len = metadata.map_or(0, |m| m.len());
    (path, modified, len)
}

fn open(path: &Path) -> Option<Dictionary> {
    Dictionary::from_path(path)
        .inspect_err(
            |error| tracing::warn!(%error, file = %path.display(), "extra dictionary failed to load"),
        )
        .ok()
}
