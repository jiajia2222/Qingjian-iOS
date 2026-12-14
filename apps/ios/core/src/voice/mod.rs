mod settings;

pub use settings::VoiceSettings;

pub fn test_voice(settings: &VoiceSettings) -> Result<String, String> {
    let config = settings
        .volcengine()
        .ok_or_else(|| "尚未选择语音识别服务".to_owned())?;
    let elapsed = qingjian_voice::volcengine::test_connection(&config)?;
    Ok(format!("连接成功（{} ms）", elapsed.as_millis()))
}
