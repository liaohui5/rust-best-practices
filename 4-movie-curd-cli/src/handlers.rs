use clap::ArgMatches;
use console_utils::input::select;
use regex::Regex;
use rpassword;
use std::error::Error;
use std::io::{Write, stdin, stdout};
use unicode_width::UnicodeWidthStr;

use crate::models::MovieItem;
use crate::services;

// 直接读取密码,会明文显示,应该使用rpassword,输入一个字符显示一个*
// pub fn read_password_from_stdin() -> Result<String, Box<dyn Error>> {
//     println!("Please enter your password: ");
//     let mut password = String::new();
//     stdin().read_line(&mut password)?;
//     Ok(password)
// }
pub fn read_password_from_stdin() -> Result<String, Box<dyn Error>> {
    let config = rpassword::ConfigBuilder::new()
        .password_feedback_mask('*')
        .build();
    let password = rpassword::prompt_password_with_config("Please enter your password: ", config)?;
    Ok(password)
}

// 处理登录
pub fn login_handler(sub_cmd: &ArgMatches) -> Result<(), Box<dyn Error>> {
    let username = sub_cmd.get_one::<String>("username").unwrap();

    // check user existen by username
    let users = services::get_users();
    let user = users
        .iter()
        .find(|u| u.username.eq_ignore_ascii_case(username));

    // user not found
    if user.is_none() {
        eprintln!("User {} not found", username);
        return Ok(());
    }

    // check password
    let user = user.unwrap();
    let password = read_password_from_stdin()?;
    if user.password != password.trim() {
        eprintln!("Invalid password");
        return Ok(());
    }

    services::user_login(user)
}

// 处理注销登录
pub fn logout_handler() -> Result<(), Box<dyn Error>> {
    services::user_logout()
}

// 列出所有电影信息(输出格式化)
pub fn list_handler() -> Result<(), Box<dyn Error>> {
    println!(
        "{:<10}{:<10}{:<10}{:<80}{:<15}",
        "id",
        "disc",
        "year",
        pad_display_width("title", 100),
        pad_display_width("remark", 15),
    );

    println!("{:-<145}", " ");
    services::get_movies().iter().for_each(|m| {
        let title = pad_display_width(&m.title, 100);
        let remark = &m.remark.as_deref().unwrap_or("");
        let remark = pad_display_width(remark, 15);
        println!(
            "{:<10}{:<10}{:<10}{:<80}{:<15}",
            m.id, m.disc, m.publish_year, title, remark,
        );
    });

    Ok(())
}

// 将填充到指定宽度
pub fn pad_display_width(s: &str, target_width: usize) -> String {
    // UnicodeWidthStr::width: 这个方法可以正确获取字符串中非 ASSIC 码的宽度(如:中文)
    let width = UnicodeWidthStr::width(s); // 当前已有的字符宽度(unicode)
    // format!("{}{}", s, " ".repeat(target_width - width))
    format!("{}{}", s, " ".repeat(target_width.saturating_sub(width)))
}

// 添加电影信息
pub fn add_handler(args: &ArgMatches) -> Result<(), Box<dyn Error>> {
    if !services::is_user_login() {
        eprintln!("Please login first");
        return Ok(());
    }

    let last_id = services::get_movies().last().map(|m| m.id).unwrap_or(0);
    let id = last_id + 1;

    let disc = args.get_one::<String>("disc").unwrap().to_owned();
    let disc = disc
        .parse::<u32>()
        .expect("failed to parse 'disc' to a number");

    let title = args.get_one::<String>("title").unwrap().to_string();
    let year = args.get_one::<String>("year").unwrap().to_string();

    let remark = args.get_one::<Option<String>>("remark");
    let remark = match remark {
        Some(remark) => remark.to_owned(),
        None => None,
    };

    let movie = MovieItem {
        id,
        disc,
        publish_year: year,
        title,
        remark,
    };

    let mut movies = services::get_movies();
    movies.push(movie);

    if let Err(e) = services::save_movies(movies) {
        eprintln!("Failed to add movie: {}", e);
    } else {
        println!("Create movie success");
    }

    Ok(())
}

// 删除电影信息
pub fn delete_handler(args: &ArgMatches) -> Result<(), Box<dyn Error>> {
    if !services::is_user_login() {
        eprintln!("Please login first");
        return Ok(());
    }
    
    if !services::is_admin() {
        eprintln!("You're not an administrator, can not delete data");
        return Ok(());
    }

    let id = args.get_one::<String>("id").unwrap().to_owned();
    let id = id.parse::<u32>().expect("Invalid id");

    services::delete_movie_item(id)
}

// 修改电影信息
pub fn update_handler(args: &ArgMatches) -> Result<(), Box<dyn Error>> {
    if !services::is_user_login() {
        eprintln!("Please login first");
        return Ok(());
    }

    // 获取所有电影信息 & 检查目标电影是否存在
    let mut movies: Vec<MovieItem> = services::get_movies();
    let target_id = args
        .get_one::<String>("id")
        .unwrap()
        .to_owned()
        .parse::<u32>()
        .expect("Invalid id");

    // 注意 iter_mut 方法, 它不会获得所有权, 但是 find 方法返回的是一个 &mut MoveItem
    let target_movie = movies.iter_mut().find(|m| m.id == target_id);
    if target_movie.is_none() {
        eprintln!("Movie not found");
        return Ok(());
    }

    let target_movie = target_movie.unwrap();

    // disc
    let disc = read_stdin_with_prompt("Enter the disc number: ")?;
    if !disc.is_empty() {
        target_movie.disc = disc
            .parse::<u32>()
            .expect("failed to parse disc to a number");
    }

    // publish year
    let year_reg = Regex::new(r"^\d{4}$")?;
    let year_str = read_stdin_with_prompt("Enter the publish year: ")?;
    if !year_str.is_empty() && year_reg.is_match(&year_str) {
        target_movie.publish_year = year_str;
    }

    // title
    let title = read_stdin_with_prompt("Enter the title: ")?;
    println!("title: {:?}", title);
    if !title.is_empty() {
        target_movie.title = title;
    }

    // remark
    // 注意: 这个不能随便改, 只能选择这 3 个选项, 主要是为了学习如何
    // 使用 console_utils::input::select 这个方法
    let remark_options = vec!["（默认）", "（儿童）", "（陪同）"];
    let selected_index = select("Please select a remark:", &remark_options);
    target_movie.remark = if selected_index == 0 {
        None
    } else {
        Some(remark_options[selected_index].to_string())
    };

    // println!("Target movie: {:?}", target_movie);
    services::save_movies(movies)
}

// 从 stdin 中读取内容
pub fn read_stdin_with_prompt(prompt: &str) -> Result<String, Box<dyn Error>> {
    println!("{}(keep empty does not modify)", prompt);
    let mut input = String::new();
    stdout().flush()?; // 反复读取要先清除 stdout 内容
    stdin().read_line(&mut input)?;
    println!("{}", "-".repeat(50));
    Ok(input.trim().to_string())
}
