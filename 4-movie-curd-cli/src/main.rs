use clap::Command;
use movie_curd_cli::{handlers, sub_cmds};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    // 0. 构建主命令
    let movie_cmd = Command::new("movie")
        .about("Manage your movie collection") // 1.当没有提供子命令时，自动显示帮助信息
        .arg_required_else_help(true) // 2. 添加各个子命令
        .subcommand(sub_cmds::create_login_cmd())
        .subcommand(sub_cmds::create_logout_cmd())
        .subcommand(sub_cmds::create_add_cmd())
        .subcommand(sub_cmds::create_list_cmd())
        .subcommand(sub_cmds::create_delete_cmd())
        .subcommand(sub_cmds::create_update_cmd());

    // 3. 解析命令行参数
    let matches = movie_cmd.get_matches();

    // 4. 匹配并处理子命令和参数
    match matches.subcommand() {
        Some(("login", args)) => handlers::login_handler(args),
        Some(("logout", _)) => handlers::logout_handler(),
        Some(("add", args)) => handlers::add_handler(args),
        Some(("delete", args)) => handlers::delete_handler(args),
        Some(("update", args)) => handlers::update_handler(args),
        Some(("list", _)) => handlers::list_handler(),
        _ => unreachable!("clap should ensure we don't get here"),
    }
}
