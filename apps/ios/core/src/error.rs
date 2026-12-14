use qingjian_dictionary::DictionaryError;

#[derive(Debug, thiserror::Error)]
pub enum IosError {
    #[error("load dictionary: {0}")]
    Dictionary(#[from] DictionaryError),

    #[error("neural model: {0}")]
    Neural(#[from] qingjian_neural::NeuralError),
}
