# DeepSeek 翻译适配器实现设计

## 概述

将 `src/adapters/deepseek.rs` 中的 mock 实现替换为真实的 HTTP 请求实现，使用 `ureq`（同步）调用 DeepSeek Chat Completions API 完成翻译。

## 改动范围

仅修改 `src/adapters/deepseek.rs` 一个文件，不涉及其他模块。

## 实现细节

### 请求构造
- 使用 `config.prompt` 中的模板字符串，通过 `replace("{{text}}", text)` 替换占位符
- 替换后的内容作为 `role: "user"` 的 message 发送
- 请求体包含 `model`（从配置读取）、`messages`（单条 user message）、`temperature: 0.3`

### HTTP 请求
- 使用 `ureq::post(endpoint).header("Authorization", "Bearer <api_key>").send_json(&request)`
- 同步调用，与 `TranslationService` trait 的同步签名一致
- 不添加 `client` 字段，直接调用 `ureq::post()` 静态方法

### 响应处理
- 检查 HTTP 状态码，非成功时读取响应体文本并返回错误
- 从 `response.into_body().read_json::<DeepseekResponse>()` 解析 JSON
- 取 `choices[0].message.content` 作为翻译结果

### 错误处理
- HTTP 传输错误由 `ureq` 返回，通过 `?` 传播
- API 返回错误（非 2xx）时，读取响应体文本作为错误信息
- 响应中无 `choices` 或 `choices` 为空时返回 `anyhow` 错误

## 不变的部分
- 数据结构定义（`DeepseekRequest`, `Message`, `DeepseekResponse`, `Choice`, `ResponseMessage`）
- `DeepseekAdapter` 结构体与 `new()` 构造函数
- `TranslationService` trait 实现签名
- `name()` 方法返回值