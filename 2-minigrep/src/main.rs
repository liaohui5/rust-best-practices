use minigrep::{Config, run};
use std::{env, process};

fn main() {
    // 0. 收集命令行参数
    let args: Vec<String> = env::args().collect();

    // 1. 构建配置信息
    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Arguments parsing error: {}", err);
        process::exit(1);
    });

    // 2.执行
    if let Err(err) = run(config) {
        eprintln!("Application error: {}", err);
        process::exit(1);
    }
}
