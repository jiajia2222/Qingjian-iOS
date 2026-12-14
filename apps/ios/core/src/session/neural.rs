//! 本地神经网络模型（含章·通变 P2C & 知意选词）：支持加载、卸载（内存告警恢复）、异步重排及真实耗时基准测试。

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use qingjian_core::sentence::SentenceScorer;
use qingjian_neural::zhiyi::ChoiceScorer;
use qingjian_neural::{CharScorer, NeuralError, P2cScorer};
use serde::Serialize;

use super::Session;
use crate::frame::Frame;

#[derive(Debug, Serialize)]
pub struct NeuralLoadResult {
    pub ok: bool,
    pub kind: String,
    pub load_ms: u64,
    pub error: String,
}

#[derive(Debug, Serialize)]
pub struct NeuralBenchmarkResult {
    pub ok: bool,
    pub kind: String,
    pub load_ms: u64,
    pub infer_ms: u64,
    pub sample_output: String,
    pub error: String,
}

impl Session {
    pub fn unload_neural(&mut self) {
        self.engine.set_async_sentence_scorer(None);
        self.engine.set_choice_model(None);
    }

    pub fn load_neural(&mut self, model_path: &Path, kind: &str) -> NeuralLoadResult {
        self.unload_neural();
        let started = Instant::now();
        match kind {
            "off" | "" => NeuralLoadResult {
                ok: true,
                kind: "off".to_owned(),
                load_ms: 0,
                error: String::new(),
            },
            "tongbian" => {
                let res = CharScorer::load(model_path).and_then(|scorer| {
                    let p2c = P2cScorer::new(scorer)
                        .ok_or(NeuralError::Corrupt("含章·通变模型缺少 <sep> 分隔符"))?;
                    let _ = p2c.0.score_p2c("ni", &["你"]);
                    Ok(Box::new(p2c) as Box<dyn SentenceScorer>)
                });
                match res {
                    Ok(scorer) => {
                        self.engine.set_async_sentence_scorer(Some(scorer));
                        NeuralLoadResult {
                            ok: true,
                            kind: "tongbian".to_owned(),
                            load_ms: started.elapsed().as_millis() as u64,
                            error: String::new(),
                        }
                    }
                    Err(error) => NeuralLoadResult {
                        ok: false,
                        kind: "tongbian".to_owned(),
                        load_ms: started.elapsed().as_millis() as u64,
                        error: error.to_string(),
                    },
                }
            }
            "zhiyi" => {
                let res = ChoiceScorer::load(model_path).and_then(|scorer| {
                    let typed = scorer.letter_units("ni");
                    let _ = scorer.score("", &typed, &["ni", "nin"]);
                    Ok(Arc::new(scorer))
                });
                match res {
                    Ok(scorer) => {
                        self.engine.set_choice_model(Some(scorer));
                        NeuralLoadResult {
                            ok: true,
                            kind: "zhiyi".to_owned(),
                            load_ms: started.elapsed().as_millis() as u64,
                            error: String::new(),
                        }
                    }
                    Err(error) => NeuralLoadResult {
                        ok: false,
                        kind: "zhiyi".to_owned(),
                        load_ms: started.elapsed().as_millis() as u64,
                        error: error.to_string(),
                    },
                }
            }
            other => NeuralLoadResult {
                ok: false,
                kind: other.to_owned(),
                load_ms: 0,
                error: format!("unknown neural kind: {other}"),
            },
        }
    }

    pub fn request_rescoring(&mut self) -> bool {
        self.engine.request_rescoring()
    }

    pub fn poll_rescoring(&mut self) -> Option<Frame> {
        if !self.engine.poll_rescoring() {
            return None;
        }
        Some(self.refresh(String::new()))
    }
}

pub fn benchmark(model_path: &Path, kind: &str) -> NeuralBenchmarkResult {
    let load_start = Instant::now();
    match kind {
        "tongbian" => {
            let scorer = match CharScorer::load(model_path)
                .and_then(|s| P2cScorer::new(s).ok_or(NeuralError::Corrupt("missing <sep>")))
            {
                Ok(s) => s,
                Err(error) => {
                    return NeuralBenchmarkResult {
                        ok: false,
                        kind: kind.to_owned(),
                        load_ms: load_start.elapsed().as_millis() as u64,
                        infer_ms: 0,
                        sample_output: String::new(),
                        error: error.to_string(),
                    };
                }
            };
            let load_ms = load_start.elapsed().as_millis() as u64;
            let infer_start = Instant::now();
            let generated = scorer.generate_with_context("今天", "tianqibucuo", 3, 12);
            let infer_ms = infer_start.elapsed().as_millis() as u64;
            NeuralBenchmarkResult {
                ok: true,
                kind: kind.to_owned(),
                load_ms,
                infer_ms,
                sample_output: generated.into_iter().next().unwrap_or_default(),
                error: String::new(),
            }
        }
        "zhiyi" => {
            let scorer = match ChoiceScorer::load(model_path) {
                Ok(s) => s,
                Err(error) => {
                    return NeuralBenchmarkResult {
                        ok: false,
                        kind: kind.to_owned(),
                        load_ms: load_start.elapsed().as_millis() as u64,
                        infer_ms: 0,
                        sample_output: String::new(),
                        error: error.to_string(),
                    };
                }
            };
            let load_ms = load_start.elapsed().as_millis() as u64;
            let infer_start = Instant::now();
            let typed = scorer.letter_units("nihao");
            let scores = scorer
                .score("我想说", &typed, &["你好", "拟好", "泥嚎"])
                .unwrap_or_default();
            let infer_ms = infer_start.elapsed().as_millis() as u64;
            NeuralBenchmarkResult {
                ok: true,
                kind: kind.to_owned(),
                load_ms,
                infer_ms,
                sample_output: format!("scores={scores:?}"),
                error: String::new(),
            }
        }
        other => NeuralBenchmarkResult {
            ok: false,
            kind: other.to_owned(),
            load_ms: 0,
            infer_ms: 0,
            sample_output: String::new(),
            error: format!("unknown model kind: {other}"),
        },
    }
}
