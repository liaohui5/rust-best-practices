use anyhow::Ok;
use serde::{Deserialize, Serialize};
use std::{env, fs, path};
use toml;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub default_provider: String,
    pub providers: Providers,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Providers {
    pub baidu: Option<BaiduConfig>,
    pub tencent: Option<TencentConfig>,
    pub aliyun: Option<AliyunConfig>,
    pub youdao: Option<YouDaoConfig>,
    pub deepseek: Option<DeepseekConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaiduConfig {
    pub app_id: String,
    pub secret: String,
    pub endpoint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YouDaoConfig {
    pub app_id: String,
    pub secret: String,
    pub endpoint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TencentConfig {
    pub secret_id: String,
    pub secret_key: String,
    pub region: String,
    pub endpoint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AliyunConfig {
    pub access_key_id: String,
    pub access_key_secret: String,
    pub endpoint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeepseekConfig {
    pub api_key: String,
    pub endpoint: String,
    pub model: String,
    pub prompt: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            default_provider: String::from("baidu"),
            providers: Providers {
                baidu: Some(BaiduConfig {
                    app_id: String::from("your_app_id"),
                    secret: String::from("your_secret"),
                    endpoint: String::from("https://api.fanyi.baidu.com/api/trans/vip/translate"),
                }),
                youdao: Some(YouDaoConfig {
                    app_id: String::from("your_app_id"),
                    secret: String::from("your_secret"),
                    endpoint: String::from("https://wpsapi.youdao.com/proxy/http/text-trans"),
                }),
                tencent: Some(TencentConfig {
                    secret_id: String::from("your_secret_id"),
                    secret_key: String::from("your_secret_key"),
                    region: String::from("ap-guangzhou"),
                    endpoint: String::from("https://tmt.tencentcloudapi.com"),
                }),
                aliyun: Some(AliyunConfig {
                    access_key_id: String::from("your_access_key_id"),
                    access_key_secret: String::from("your_access_key_secret"),
                    endpoint: String::from("https://translate.aliyuncs.com"),
                }),
                deepseek: Some(DeepseekConfig {
                    api_key: String::from("your_deepseek_api_key"),
                    endpoint: String::from("https://api.deepseek.com/v1/chat/completions"),
                    model: String::from("deepseek-v4-flash"),
                    prompt: String::from("请帮我翻译下列文本: {{text}}"),
                }),
            },
        }
    }
}

impl Config {
    pub fn get_config_path(&self) -> anyhow::Result<path::PathBuf> {
        // ensure HOME env var exists
        let home_path = env::var("HOME")?;

        // ~/.config
        let conf_path = path::PathBuf::from(home_path).join(".config");
        if !conf_path.exists() {
            fs::create_dir_all(&conf_path)?;
        }

        // ~/.config/fanyi-cli
        let fanyicli_path = conf_path.join("fanyi-cli");
        if !fanyicli_path.exists() {
            fs::create_dir_all(&fanyicli_path)?;
        }

        // ~/.config/git-cz/config.toml
        Ok(fanyicli_path.join("config.toml"))
    }

    pub fn config_file_exists(&self) -> anyhow::Result<bool> {
        let config_path = self.get_config_path()?;

        let result = std::fs::exists(&config_path);
        if result.is_err() {
            return Ok(false);
        }

        return Ok(result.unwrap());
    }

    pub fn init_config_file(&self) -> anyhow::Result<()> {
        let toml_contents = toml::to_string(self)?;
        let config_path = self.get_config_path()?;
        fs::write(&config_path, toml_contents)?;
        println!("Config is created: {:?}", config_path);
        Ok(())
    }

    pub fn load_config(&self) -> anyhow::Result<Self> {
        let config_path = self.get_config_path()?;
        let content = fs::read_to_string(&config_path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }
}
