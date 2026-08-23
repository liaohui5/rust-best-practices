use std::error;
use std::fs;

// 读取文件内容执行匹配
pub fn run(config: Config) -> Result<(), Box<dyn error::Error>> {
    let contents = fs::read_to_string(&config.file_path)?;

    // 输出匹配到的结果
    for line in search(config, &contents) {
        println!("{}", line);
    }

    Ok(())
}

// 搜索
pub fn search(config: Config, contents: &str) -> Vec<&str> {
    let results: Vec<&str> = contents
        .lines()
        .filter(|line| {
            if config.ignore {
                line.to_lowercase()
                    .contains(config.query_str.to_lowercase().as_str())
            } else {
                line.contains(config.query_str.as_str())
            }
        })
        .collect();
    results
}

// 配置
#[allow(unused)]
pub struct Config {
    pub query_str: String,
    pub file_path: String,
    pub ignore: bool,
}

impl Config {
    // 读取命令行参数构建配置实例
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("Not Enough Arguments");
        }

        // minigrep hello example.txt
        let query_str = args[1].to_string();
        let file_path = args[2].to_string();

        let mut config = Config {
            query_str,
            file_path,
            ignore: false,
        };

        for arg in args.iter().skip(3) {
            // minigrep hello example.txt -i
            // minigrep hello example.txt --ignore
            if arg == "--ignore" || arg == "-i" {
                config.ignore = true;
            }
        }

        Ok(config)
    }
}

#[cfg(test)]
pub mod minigrep_test {
    use super::*;

    #[test]
    fn test_build_config() {
        let args: Vec<String> = vec![
            String::from("minigrep"),
            String::from("hello"),
            String::from("example.txt"),
        ];

        let config = Config::build(&args).unwrap();
        assert_eq!(config.query_str, "hello");
        assert_eq!(config.file_path, "example.txt");
    }

    #[test]
    fn test_search() {
        let config = Config {
            query_str: String::from("hello"),
            file_path: String::from("example.txt"),
            ignore: false,
        };

        let contents = "hello world\nhello world\nHELLO WORLD";
        let results = search(config, contents);
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_search_ignore_case() {
        let config = Config {
            query_str: String::from("hello"),
            file_path: String::from("example.txt"),
            ignore: true,
        };

        let contents = "hello world\nhello world\nHELLO WORLD";
        let results = search(config, contents);
        assert_eq!(results.len(), 3);
    }
}
