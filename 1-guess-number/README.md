## 介绍

这个是书上的练习例子, 这是最简单的例子

## 需求

1. 生成一个随机数(1-10)
2. 读取用户输入字符串
3. 将用户输入的字符串解析为数字
4. 对比用户输入的数字与随机数是否相等, 并输出提示
5. 控制输入的机会


## 学习完 struct 后, 还可以改进这个例子

```rust
use rand::random_range;
use std::cmp::Ordering;
use std::io;

// 将控制游戏逻辑的字段放到一个结构体中
struct GuessNumberConfig {
    is_debug_mode: bool,
    anwser_number: u32,
    input_content: String,
    guess_chances: u32,
    min_number: u32,
    max_number: u32,
}

// 实现一些配置字段的方法
impl GuessNumberConfig {
    fn new() -> Self {
        Self {
            is_debug_mode: false,
            anwser_number: 0,
            input_content: String::new(),
            guess_chances: 1,
            min_number: 1,
            max_number: 10,
        }
    }

    // 设置调试模式
    fn set_debug_mode(&mut self, is_debug_mode: bool) {
        self.is_debug_mode = is_debug_mode;
    }

    // 设置答案随机数
    fn set_anwser_number(&mut self) {
        self.anwser_number = random_range(self.min_number..=self.max_number);
    }

    // 设置输入内容
    fn set_input_content(&mut self, input_str: String) {
        self.input_content = input_str;
    }

    // 解析输入内容为数字
    fn parse_input_content(&self) -> u32 {
        let num: u32 = self
            .input_content
            .clone()
            .trim()
            .parse()
            .expect("failed to parse input content to a number");
        num
    }

    // 设置猜测机会
    fn set_guess_chances(&mut self, guess_chances: u32) {
        self.guess_chances = guess_chances;
    }

    // 是否还有猜测机会
    fn has_guess_chances(&self) -> bool {
        self.guess_chances > 0
    }

    // 减少猜测机会
    fn decrease_guess_chances(&mut self) {
        self.set_guess_chances(self.guess_chances - 1);
    }

    // 设置答案随机数最小数字
    fn set_min_number(&mut self, min_num: u32) {
        self.min_number = min_num;
    }

    // 设置答案随机数最大数字
    fn set_max_number(&mut self, max_num: u32) {
        self.max_number = max_num;
    }
}

fn main() {
    println!("=== 猜数字游戏 ===");

    let mut config = GuessNumberConfig::new();
    config.set_debug_mode(true);
    config.set_guess_chances(3);
    config.set_anwser_number();
    config.set_min_number(1);
    config.set_max_number(9);

    // 是否输出调试信息(告知答案)
    if config.is_debug_mode {
        println!("答案数字是:{}", config.anwser_number);
    }

    loop {
        // 判断猜测机会
        if !config.has_guess_chances() {
            println!("机会用完了, 游戏结束，答案是:{}", config.anwser_number);
            break;
        }

        // 输出提示信息
        print!(
            "请输入一个数字({}-{}):",
            config.min_number, config.max_number
        );
        println!(",你还有{}次机会", config.guess_chances);

        // 获取用户输入并设置到结构体字段中
        let mut input_str = String::new();
        io::stdin().read_line(&mut input_str).expect("fail to read");
        config.set_input_content(input_str);

        // 解析输入内容为数字并判断大小
        let input_num = config.parse_input_content();
        match config.anwser_number.cmp(&input_num) {
            Ordering::Less => println!("你输入的数字太小了"),
            Ordering::Greater => println!("你输入的数字太大了"),
            Ordering::Equal => {
                println!("恭喜你猜对了, 你赢了 ^_^ ");
                break;
            }
        }

        // 设置猜测机会(减少一次)
        config.decrease_guess_chances();
    }
}
```
