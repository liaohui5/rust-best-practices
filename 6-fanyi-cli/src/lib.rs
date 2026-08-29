pub mod cli;
pub mod config;
pub mod handler;
pub mod service;
pub mod adapters {
    pub mod aliyun;
    pub mod baidu;
    pub mod deepseek;
    pub mod tencent;
    pub mod youdao;

    // 直接导出
    pub use aliyun::AliyunAdapter;
    pub use baidu::BaiduAdapter;
    pub use deepseek::DeepseekAdapter;
    pub use tencent::TencentAdapter;
    pub use youdao::YoudaoAdapter;
}
