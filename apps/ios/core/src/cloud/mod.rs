mod settings;

pub use settings::CloudSettings;

use qingjian_predict::{ConnectionTest, PredictError};

pub fn test_connection(settings: &CloudSettings) -> Result<String, String> {
    let config = settings.predict_config();
    let report = ConnectionTest::start(&config)
        .and_then(ConnectionTest::wait)
        .map_err(|error| describe(&error))?;
    Ok(format!(
        "连接成功：{}（{} ms）",
        report.model,
        report.elapsed.as_millis()
    ))
}

fn describe(error: &PredictError) -> String {
    match error {
        PredictError::MissingApiKey(_) => "尚未填写 API 密钥".to_owned(),
        PredictError::Timeout(ms) => format!("{ms} ms 内未响应，请检查接口地址与网络"),
        _ if error.is_account_failure() => "密钥无效、余额不足或无访问权限".to_owned(),
        PredictError::EmptyReply | PredictError::BudgetExhausted => {
            "接口已连通，但模型未返回内容，请尝试更换模型".to_owned()
        }
        _ => format!("连接失败：{error}"),
    }
}
