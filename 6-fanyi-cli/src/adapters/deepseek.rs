use crate::config::DeepseekConfig;
use crate::service::TranslationService;

use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
struct DeepseekRequest {
    model: String,
    messages: Vec<Message>,
    temperature: f32,
}

#[derive(Debug, Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct DeepseekResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: ResponseMessage,
}

#[derive(Debug, Deserialize)]
struct ResponseMessage {
    content: String,
}

pub struct DeepseekAdapter {
    config: DeepseekConfig,
}

impl DeepseekAdapter {
    pub fn new(config: DeepseekConfig) -> Self {
        Self { config }
    }
}

impl TranslationService for DeepseekAdapter {
    fn translate(&self, text: &str) -> Result<String> {
        let content = self.config.prompt.replace("{{text}}", text);

        let request = DeepseekRequest {
            model: self.config.model.clone(),
            messages: vec![Message {
                role: String::from("user"),
                content,
            }],
            temperature: 0.3,
        };

        let response = ureq::post(&self.config.endpoint)
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("Accept", "application/json")
            .send_json(&request)
            .map_err(|e| anyhow!("DeepSeek API 请求失败: {}", e))?;

        if !response.status().is_success() {
            let error_text = response
                .into_body()
                .read_to_string()
                .unwrap_or_default();
            return Err(anyhow!("DeepSeek API 错误: {}", error_text));
        }

        let data: DeepseekResponse = response
            .into_body()
            .read_json()
            .map_err(|e| anyhow!("DeepSeek API 响应解析失败: {}", e))?;

        let result = data
            .choices
            .into_iter()
            .next()
            .ok_or_else(|| anyhow!("DeepSeek API 返回结果为空"))?
            .message
            .content;

        Ok(result)
    }

    fn name(&self) -> &str {
        "DeepSeek 翻译"
    }
}