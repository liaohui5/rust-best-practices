use crate::config::AliyunConfig;
use crate::service::TranslationService;
use anyhow::{self, Result};
use std::collections::BTreeMap;

#[allow(unused)]
struct AliyunRequest {}

#[allow(unused)]
struct AliyunResponse {}

#[allow(unused)]
pub struct AliyunAdapter {
    config: AliyunConfig,
}

impl AliyunAdapter {
    pub fn new(config: AliyunConfig) -> Self {
        Self { config }
    }

    #[allow(unused)]
    fn generate_signature(params: &BTreeMap<&str, &str>, secret: &str) -> String {
        return String::from("mock-aliyun-api-signature-string");
    }
}

impl TranslationService for AliyunAdapter {
    fn translate(&self, text: &str) -> Result<String> {
        // 这个项目的重点是如何实现 适配器 模式 + 如何发送请求
        // 而不在于 继承 各种提供商具体的翻译接口, 所以
        // 这个服务就不具体实现了, 想要实现可以看在线问答
        // https://www.alibabacloud.com/help/zh/machine-translation/developer-reference/api-reference-machine-translation-universal-version-call-guide
        let translate_text = format!("aliyun 翻译服务未实现, 无法翻译:{}", text);
        Ok(translate_text)
    }

    fn name(&self) -> &str {
        "阿里云翻译"
    }
}
