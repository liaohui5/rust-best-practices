use serde::{Deserialize, Serialize};

// 电影信息
#[derive(Debug, Serialize, Deserialize)]
pub struct MovieItem {
    pub id: u32,
    pub disc: u32,
    pub publish_year: String,
    pub title: String,
    pub remark: Option<String>,
}

// 用户信息
#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub id: u32,
    pub username: String,
    pub password: String,
    pub role: Role,
}

// 用户角色
#[derive(Debug, Serialize, Deserialize)]
pub enum Role {
    Admin,
    User,
}

// 让 Role 可以使用 == 和 != 运算符
impl PartialEq for Role {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Role::Admin, Role::Admin) => true,
            (Role::User, Role::User) => true,
            (Role::Admin, Role::User) => false,
            (Role::User, Role::Admin) => false,
        }
    }
}