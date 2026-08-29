use crate::cli::{Cli, Provider};
use crate::config::Config;
use crate::service::ServiceFactory;

use anyhow::{self, Ok, bail};

// 初始化配置文件
pub fn init_config_file() -> anyhow::Result<()> {
    let config = Config::default();

    if config.config_file_exists()? {
        println!("config file already exists: {:?}", config.get_config_path());
        return Ok(());
    }

    config.init_config_file()
}

// 翻译
pub fn translate(cli: Cli) -> anyhow::Result<()> {
    // 如果没有输入要翻译的文本, 应该报错
    if cli.text.is_none() {
        bail!("Please provide text for translation");
    }

    // 检查配置文件是否存在
    let config = Config::default();
    if !config.config_file_exists()? {
        println!("config file not exists, please run `init-config` first");
        return Ok(());
    }

    // 加载配置, 如果设置 --provider 参数就使用
    // 没有设置就使用配置文件中的 default_provider
    let config = config.load_config()?;
    let provider_name = match cli.provider {
        Some(provider) => match provider {
            Provider::Baidu => "baidu",
            Provider::Deepseek => "deepseek",
            Provider::Aliyun => "aliyun",
            Provider::Tencent => "tencent",
            Provider::Youdao => "youdao",
        },
        None => &config.default_provider,
    };

    // 创建服务 -> 发送翻译请求 -> 获得翻译后的文本
    let service = ServiceFactory::create(provider_name, &config)?;
    let translated_text = service.translate(&cli.text.unwrap())?;

    // 格式化输出
    println!("{}", "-".repeat(20));
    println!("{}", service.name());
    println!("{}", "-".repeat(20));
    println!("{}", translated_text);

    Ok(())
}
