use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{error, fs, path};

// 自动增长 id, 调用一次 next 就自增一次, 保证 id 不会重复
#[derive(Debug)]
struct AutoIncrementId(u32);
impl AutoIncrementId {
    fn new() -> Self {
        Self(0)
    }

    fn next(&mut self) -> u32 {
        let x = self.0;
        self.0 += 1;
        x
    }
}

// 解析后的电影信息(根据 DVDs.txt 中数据来的)
#[derive(Debug, Serialize, Deserialize)]
pub struct MovieItem {
    pub id: u32,
    pub disc: u32,
    pub publish_year: String,
    pub title: String,
    pub remark: Option<String>,
}

// 读取文件 -> 解析数据 -> 序列化数据 -> 保存到 json 文件
pub fn read_file_to_json(file_path: path::PathBuf) -> Result<path::PathBuf, Box<dyn error::Error>> {
    let mut auto_uid = AutoIncrementId::new();
    let contents = fs::read_to_string(&file_path)?;
    let lines = contents.lines().map(str::trim).filter(|l| !l.is_empty());
    let mut movie_items = Vec::new();

    let mut disc: u32 = 0;
    for line in lines {
        if let Some(id) = parse_disc(line) {
            disc = id;
            continue;
        }

        let some_movie = parse_movie_item(auto_uid.next(), disc, line);
        if let Some(movie_item) = some_movie {
            movie_items.push(movie_item);
        }
    }

    // println!("{:?}", movie_items[0]);
    save_to_json(file_path, movie_items)
}

fn save_to_json(
    origin_file_path: path::PathBuf,
    movies: Vec<MovieItem>,
) -> Result<path::PathBuf, Box<dyn error::Error>> {
    // /home/uname/dvd1.txt -> /home/uname/dvd1.json
    let target_file_path = origin_file_path.with_extension("json");
    let movies_json_data = serde_json::to_string_pretty(&movies)?;
    fs::write(&target_file_path, movies_json_data)?;
    Ok(target_file_path)
}

// 分析字符串 -> 构建 MovieItem 实例
fn parse_movie_item(id: u32, disc: u32, line: &str) -> Option<MovieItem> {
    let reg = Regex::new(r"^(\d{4})(.*?)(（.*）)?$").unwrap();
    
    // captures 是正则表达式 () 中捕获的内容
    reg.captures(line).map(|cap| MovieItem {
        id,
        disc,
        publish_year: cap.get(1).unwrap().as_str().trim().to_string(),
        title: cap.get(2).unwrap().as_str().trim().to_string(),
        remark: cap.get(3).map(|m| m.as_str().trim().to_string()),
    })
}

// 解析 disc id
fn parse_disc(line: &str) -> Option<u32> {
    // 1. or 11. or 111.
    let reg = regex::Regex::new(r"^(\d+)\.$").unwrap();

    // match and parse captures[1] to u32
    reg.captures(line)
        .map(|cap| cap.get(1).unwrap().as_str().parse::<u32>().unwrap())
}
