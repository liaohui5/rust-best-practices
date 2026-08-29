use clap::{Parser, ValueEnum};

#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about = "translate text CLI Tool",
    long_about = "translate text with providers CLI tool"
)]
pub struct Cli {
    /// init config file
    #[arg(short, long, default_value_t = false)]
    pub init_config: bool,

    /// translate service provider
    #[arg(short, long, value_enum)]
    pub provider: Option<Provider>,

    /// input text to translation
    #[arg(value_name = "TEXT")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, ValueEnum)]
pub enum Provider {
    Baidu,
    Deepseek,
    Tencent,
    Youdao,
    Aliyun,
}

/*
如何设置某个参数的值必须是指定范围的值

1.设置 arg() 宏 value_enum 字段
#[arg(short, long, value_enum)]

2.将被 arg() 宏修饰的字段的类型设置为枚举
pub provider: Option<Provider>, // Option 表示可选参数, 如果必选可以去除 Option

3.将给枚举类型加上 ValueEnum 宏
#[derive(Debug, Clone, ValueEnum)]
enum Provider {
    Baidu,
    DeepSeek,
    Tencent,
    Aliyun,
}

4.此时 Cli.provider 字段默认为 Baidu
*/
