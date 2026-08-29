use anyhow::{Result, anyhow};

use crate::adapters::{
    // 适配器
    AliyunAdapter,
    BaiduAdapter,
    DeepseekAdapter,
    TencentAdapter,
    YoudaoAdapter,
};
use crate::config::Config;

// 目标接口: 所有翻译服务都要实现这个 trait
pub trait TranslationService: Send + Sync {
    fn translate(&self, text: &str) -> Result<String>;
    fn name(&self) -> &str;
}

// 服务工厂: 用于创建对应的翻译服务适配器
// 注意: 翻译服务适配器必须实现 TranslationService 接口(或者叫 trait)
pub struct ServiceFactory;

impl ServiceFactory {
    pub fn create(provider: &str, config: &Config) -> Result<Box<dyn TranslationService>> {
        match provider {
            "baidu" => {
                let baidu_config = config
                    .providers
                    .baidu
                    .as_ref()
                    .ok_or_else(|| anyhow!("百度翻译配置不存在"))?
                    .clone();
                Ok(Box::new(BaiduAdapter::new(baidu_config)))
            }
            "deepseek" => {
                let deepseek_config = config
                    .providers
                    .deepseek
                    .as_ref()
                    .ok_or_else(|| anyhow!("DeepSeek 配置不存在"))?
                    .clone();
                Ok(Box::new(DeepseekAdapter::new(deepseek_config)))
            }
            "youdao" => {
                let youdao_config = config
                    .providers
                    .youdao
                    .as_ref()
                    .ok_or_else(|| anyhow!("有道翻译配置不存在"))?
                    .clone();
                Ok(Box::new(YoudaoAdapter::new(youdao_config)))
            }
            "tencent" => {
                let tencent_config = config
                    .providers
                    .tencent
                    .as_ref()
                    .ok_or_else(|| anyhow!("腾讯翻译配置不存在"))?
                    .clone();
                Ok(Box::new(TencentAdapter::new(tencent_config)))
            }
            "aliyun" => {
                let aliyun_config = config
                    .providers
                    .aliyun
                    .as_ref()
                    .ok_or_else(|| anyhow!("阿里云翻译配置不存在"))?
                    .clone();
                Ok(Box::new(AliyunAdapter::new(aliyun_config)))
            }
            _ => Err(anyhow!("不支持的翻译服务: {}", provider)),
        }
    }
}
