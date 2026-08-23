## 介绍

这个RustBook中的例子, 主要演示了: `在不依赖任何开源库的情况下, 如何构建一个命令行程序, 并优雅的处理其参数`, 
非常适合那些简单的, 没有复杂子命令的命令行程序

## 需求

1. 收集命令行参数
2. 根据收集的参数构建配置(Config)
    1. 读取的文件路径
    2. 要搜索的字符串内容
    3. `--ignore` or `-i` 是否忽略大小写搜索
3. 根据配置读取文件内容遍历每一行, 看是否包含要搜索的内容

## 用法

```sh
# 读取 example.txt 所有行, 输出带有 "are" 的行
minigrep example.txt "are"

# 读取 example.txt 所有行, 输出带有 "are" 的行(忽略大小写, 如 "Are" 也算)
minigrep example.txt "are" --ignore
```
