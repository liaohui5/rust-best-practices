use crate::config::YouDaoConfig;
use crate::service::TranslationService;
use anyhow::Result;

#[allow(unused)]
pub struct YoudaoRequest {
    // 有道接口请求所需要的参数
}

#[allow(unused)]
pub struct YoudaoResponse {
    // 有道接口响应的数据结构
}

#[allow(unused)]
pub struct YoudaoAdapter {
    config: YouDaoConfig,
}

#[allow(unused)]
impl YoudaoAdapter {
    pub fn new(config: YouDaoConfig) -> Self {
        Self { config }
    }

    /// 生成有道翻译 接口签名 签名字符串
    fn generate_sign() -> String {
        return String::from("mock-youdao-api-signature-string");
    }
}

impl TranslationService for YoudaoAdapter {
    fn translate(&self, text: &str) -> Result<String> {
        // https://ai.youdao.com/DOCSIRMA/html/trans/api/wbfy/
        let result = format!("Youdao服务未实现, 无法翻译: {}", text);
        Ok(result)
    }

    fn name(&self) -> &str {
        "有道翻译"
    }
}
