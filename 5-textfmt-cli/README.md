## 介绍

这个项目的重点与 `4-movie-curd-cli` 差不多, 都是用 `clap` 实现命令行程序,
不同的是, 这个项目的重点是用 `clap` 的 derive 宏来实现, 而不是用 `builder API`

## 使用

```sh
# 顶级参数
textfmt --debug --format

# 子命令
textfmt -d -f=json upper "Hello World"
textfmt -d -f=json lower "Hello World"
textfmt -d -f=json contains --keyword="hello" "Hello World"
textfmt -d -f=json contains --keyword="hello" --ignore-case "Hello World"
```
