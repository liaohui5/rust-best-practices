## 介绍

实现命令行对数据的 CURD

## 设计需求

1. 认证: users.json 模拟数据库数据
2. 电影信息: 使用 movies.json 模拟数据库数据
3. 子命令 + 子命令参数

```txt
Manage your movie collection

Usage: movie_curd_cli [COMMAND]

Commands:
  login   Log into the movie management system
  logout  Log out from the movie management system
  add     Add a new movie
  list    List all movies
  delete  Delete a movie by ID
  update  Update a movie's attributes
  help    Print this message or the help of the given subcommand(s)

Options:
  -h, --help  Print help
```
