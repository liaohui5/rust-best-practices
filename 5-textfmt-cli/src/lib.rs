use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name="textfmt", version, about="text formatter CLI tools", long_about=None)]
pub struct Cli {
    /// Print debug info
    #[arg(short, long, default_value_t = false)]
    pub debug: bool,

    /// Print by format
    #[arg(short, long)]
    pub format: Option<String>,

    /// Subcommand
    #[command(subcommand)]
    pub subcmds: Option<SubCmds>,
}

#[derive(Subcommand, Debug)]
pub enum SubCmds {
    /// convert to uppercase
    Upper {
        /// input string
        text: String,
    },

    /// convert to lowsercase
    Lower {
        /// input string
        text: String,
    },

    /// search keyword is in string
    Contains {
        /// search keyword
        #[arg(short, long)]
        keyword: String,

        /// ignore case for search
        #[arg(short, long, default_value_t = false)]
        ignore_case: bool,

        /// input string
        text: String,
    },
}

/*
由于宏API用起来很方便, 但是感觉很复杂, 所以加个注释:

=== 1.构建命令行程序宏
#[derive(Parser, Debug)]
    1. Parser 表示解析命令行参数(必须作用于 struct)
    2. Debug  表示让这个 struct 实例可以被 println! 输出

#[command(name="textfmt", version, about="xxx", long_about = None)]
    0. 这个宏也必须作用于 struct
    1. name: 表示设置命令程序的名称
    2. version: 表示实现 --version 参数, 它自动读取 Cargo.toml 中的 version 字段
    3. about: 表示设置简短描述信息
    4. long_about: 表示设置详细的描述信息

=== 2.命令行程序的顶级参数(textfmt --debug)
struct Cli {
    /// Print debug infomation // 表示设置 debug 参数的描述信息(--help 时显示)
    #[arg(short, long, default_value_t = false)]
    debug: bool
}

#[arg(short, long, default_value_t = false)]
0. 这个宏必须作用于被 #[command()] 宏修饰的 struct 的字段
1. short: 表示可以使用 -d 这样的参数(一个短横线加字段的首字母)
2. long: 表示可以使用 --debug 这种参数(两个短横线加字段名)
3. default_value_t: 表示这个字段的默认值

=== 3. 命令行程序的子命令(textfmt --debug upper "hello world")
#[command(subcommand)]
subcmds: Option<SubCmds>,

0. 这个宏必须作用于被 #[command()] 宏修饰的 struct 的字段(字段叫什么无所谓)
1. Option<X> 中的这个 X 必须是一个枚举, 因为子命令是有限的
2. 子命令枚举必须用 #[derive(Subcommand)] 来修饰
3. 子命令枚举的字段就是子命令的名称
4. 子命令的参数与顶层命令的参数一样, 都必须用 #[arg(short, long)] 这个宏来修饰
5. 子命令的无名参数不能用 #[arg(short, long)] 修饰
    text fmt -d -f=json upper "hello"
    其中这个 "hello" 就是无名参数, 没有 -x/--xxx 的前缀
    如果有多个无名参数, 会按照顺序排列

    定义:
    #[derive(Subcommand, Debug)]
    enum SubCmds {
        /// Convert to uppercase
        Upper {
            text1: String,
            text2: String,
        },
    }

    使用:
    textfmt -d -f=json upper "txt1" "txt2"

注: 无名参数不用被 #[arg(short, long)] 宏修饰
无名参数与有名参数混合, 使用方式如下:
textfmt --debug --format=json contains --keyword="hello" "hello world"
那么 keyword 就会解析为: "hello", text(无名参数)会解析为 "hello world"
*/
