use crate::config::TencentConfig;
use crate::service::TranslationService;
use anyhow::{self, Ok, Result};

#[allow(unused)]
pub struct TencentRequest {
    // 有道接口请求所需要的参数
}

#[allow(unused)]
pub struct TencentResponse {
    // 有道接口响应的数据结构
}

#[allow(unused)]
pub struct TencentAdapter {
    config: TencentConfig,
}

#[allow(unused)]
impl TencentAdapter {
    pub fn new(config: TencentConfig) -> Self {
        Self { config }
    }

    /// 腾讯云 翻译接口 签名
    fn generate_signature() -> String {
        return String::from("mock-tencent-api-signature-string");
    }
}

impl TranslationService for TencentAdapter {
    fn translate(&self, text: &str) -> Result<String> {
        // https://cloud.tencent.cn/document/product/551/15615
        let result = format!("Tencent服务未实现, 无法翻译: {}", text);
        Ok(result)
    }

    fn name(&self) -> &str {
        "腾讯云翻译"
    }
}
