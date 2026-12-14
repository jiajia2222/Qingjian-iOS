# AI API 配置

打开主应用 **AI** 标签，填写兼容 OpenAI Chat Completions 的 Base URL、模型名称和 API Key。Base URL 指向 API 根路径，例如带 `/v1` 的地址；Groq、OpenRouter、DeepSeek、Ollama 等可用自己的 API URL 与模型名称。页面提供模型列表查询和连通性测试。

API Key 通过系统 Keychain access group 在主应用与键盘扩展间共享；不会写入 App Group 偏好或 Rust 日志。设置页保存但不立即自动发送文本。

- **云端候选联想**默认关闭。开启后，Core 按自身防抖/间隔与超时配置，把组句拼音和有限的光标周围文本发送给用户选择的服务商。密码输入框会标记为私密输入，不发送上下文。
- **翻译**使用上游 Rust `qingjian-predict` 兼容服务路径，由用户显式点“开始翻译”；目标语言可选英语、日语、西班牙语、越南语或德语。
- **润色与续写**通过兼容 Chat Completions 的 SSE stream 逐段展示，用户点击后才发送；取消按钮会取消 URLSession 请求。
- 模型列表仅在用户点按“获取模型列表”后请求 `/models`。Ollama 的 URL 从 iPhone/iPad 访问时指向设备可达的主机地址，不会自动转发到你的电脑。
- 本地网络 HTTP 只对局域网、`.local` 和 IP 目标开放；公网服务应使用 HTTPS。iOS 的本地网络授权仍由系统控制。

不配置 Key、不开联想时，键盘默认仅使用本地 Rust 引擎。实际 provider 兼容性尚未经过 Apple Actions/真实网络环境验证。
