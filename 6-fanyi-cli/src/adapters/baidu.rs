use crate::config::BaiduConfig;
use crate::service::TranslationService;
use anyhow::{Result, anyhow};
use md5;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
struct BaiduRequest {
    q: String,
    from: String,
    to: String,
    appid: String,
    salt: String,
    sign: String,
}

#[derive(Debug, Deserialize)]
struct BaiduResponse {
    trans_result: Option<Vec<BaiduTranslation>>,
    error_code: Option<String>,
    error_msg: Option<String>,
}

#[derive(Debug, Deserialize)]
struct BaiduTranslation {
    dst: String,
}

pub struct BaiduAdapter {
    config: BaiduConfig,
}

impl BaiduAdapter {
    pub fn new(config: BaiduConfig) -> Self {
        Self { config }
    }

    fn generate_sign(&self, q: &str, salt: &str) -> String {
        // 按照规则, 生成签名参数
        // 在线文档: https://fanyi-api.baidu.com/doc/23
        let raw = format!("{}{}{}{}", self.config.app_id, q, salt, self.config.secret);
        format!("{:x}", md5::compute(raw.as_bytes()))
    }
}

impl TranslationService for BaiduAdapter {
    fn translate(&self, text: &str) -> Result<String> {
        let salt = chrono::Utc::now().timestamp().to_string();
        let sign = self.generate_sign(text, &salt);

        let form = BaiduRequest {
            q: text.to_string(),
            from: String::from("auto"),
            to: String::from("zh"),
            appid: self.config.app_id.clone(),
            salt: salt.clone(),
            sign,
        };

        let response = ureq::post(&self.config.endpoint)
            .header("Accept", "application/json")
            .send_form([
                ("q", form.q),
                ("from", form.from),
                ("to", form.to),
                ("appid", form.appid),
                ("salt", form.salt),
                ("sign", form.sign),
            ])?;

        let data: BaiduResponse = response.into_body().read_json()?;
        if let Some(error_code) = data.error_code {
            return Err(anyhow!(
                "百度翻译错误({}): {}",
                error_code,
                data.error_msg.unwrap_or_default()
            ));
        }

        let result = data
            .trans_result
            .ok_or_else(|| anyhow!("翻译结果为空"))?
            .into_iter()
            .map(|t| t.dst)
            .collect::<Vec<_>>()
            .join(" ");

        Ok(result)
    }

    fn name(&self) -> &str {
        "百度翻译"
    }
}
