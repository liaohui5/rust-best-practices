use crate::models::{MovieItem, Role, User};

use std::error::Error;
use std::{fs, vec};

const SESSION_FILE_KEY: &str = ".session";
const USERS_FILE_KEY: &str = "users.json";
const MOVIES_FILE_KEY: &str = "movies.json";

// 只调用一次,用于初始化 users
pub fn init_users() -> Result<(), Box<dyn Error>> {
    let users = vec![
        User {
            id: 1,
            username: "admin".to_string(),
            password: "123456".to_string(),
            role: Role::Admin,
        },
        User {
            id: 2,
            username: "tom".to_string(),
            password: "123456".to_string(),
            role: Role::User,
        },
        User {
            id: 3,
            username: "jerry".to_string(),
            password: "123456".to_string(),
            role: Role::User,
        },
    ];

    let json_str = serde_json::to_string_pretty(&users)?;
    fs::write(USERS_FILE_KEY, json_str)?;
    Ok(())
}

// 从文件数据库中读取 users 信息
pub fn get_users() -> Vec<User> {
    let res = fs::read_to_string(USERS_FILE_KEY);
    if res.is_err() {
        return vec![];
    }

    let json_str = res.unwrap();
    serde_json::from_str::<Vec<User>>(&json_str).unwrap_or(vec![])
}

// 从文件数据库中读取 movies 信息
pub fn get_movies() -> Vec<MovieItem> {
    let res = fs::read_to_string(MOVIES_FILE_KEY);
    if res.is_err() {
        return vec![];
    }

    let json_str = res.unwrap();
    serde_json::from_str::<Vec<MovieItem>>(&json_str).unwrap_or(vec![])
}

// 将 movies 信息保存到文件数据库
pub fn save_movies(movies: Vec<MovieItem>) -> Result<(), Box<dyn Error>> {
    // 注意 to_string 会生成紧凑没有缩进, 所有数据都在一行的 json 字符串
    // 而 to_string_pretty 则会生成对人类可读性更好且带有缩进的 json 字符串
    let json_str = serde_json::to_string_pretty(&movies)?;
    fs::write(MOVIES_FILE_KEY, json_str)?;
    Ok(())
}

// 根据文件数据库判断用户是否已经登录
pub fn is_user_login() -> bool {
    fs::exists(SESSION_FILE_KEY).unwrap()
}

// 获取已经登录的用户信息(从文件中读取)
pub fn get_logined_user() -> Option<User> {
    if !is_user_login() {
        return None;
    }

    let user_result = fs::read_to_string(SESSION_FILE_KEY);
    if user_result.is_err() {
        return None;
    }

    let user_json = user_result.unwrap();
    let res = serde_json::from_str::<User>(&user_json);
    if res.is_err() {
        return None;
    }

    Some(res.unwrap())
}

// 当前登录的用户是否是管理员(Admin)角色
pub fn is_admin() -> bool {
    if !is_user_login() {
        return false;
    }

    let user_opt = get_logined_user();
    if let Some(user) = user_opt {
        user.role == Role::Admin
    } else {
        false
    }
}

// 登录: 将用户信息保存的文件数据库
pub fn user_login(user: &User) -> Result<(), Box<dyn Error>> {
    let user_json = serde_json::to_string(user)?;
    fs::write(SESSION_FILE_KEY, user_json)?;
    println!("Login success");
    Ok(())
}

// 注销: 将用户信息从文件数据库中删除
pub fn user_logout() -> Result<(), Box<dyn Error>> {
    if is_user_login() {
        fs::remove_file(SESSION_FILE_KEY)?;
    }
    println!("Logout success");
    Ok(())
}

// 增加电影信息
pub fn append_movie_item(movie: MovieItem) -> Result<(), Box<dyn Error>> {
    let mut movies = get_movies();
    movies.push(movie);

    if let Err(e) = save_movies(movies) {
        eprintln!("Failed to add movie: {}", e);
    } else {
        println!("Create movie success");
    }

    Ok(())
}

// 删除电影信息
pub fn delete_movie_item(id: u32) -> Result<(), Box<dyn Error>> {
    let movies = get_movies().into_iter().filter(|m| m.id != id).collect();
    save_movies(movies)
}