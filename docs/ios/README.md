# iOS 移植状态

这是社区维护的 iOS 26 / iPadOS 26 移植，不是青简官方应用。现阶段交付的是可审查的工程与 Rust 核心接入代码；Apple 构建、模拟器和真机结果必须以本仓库 Actions 的实际日志为准。

## 上游基线

- 核对时最新稳定发布为 [v0.4.1](https://github.com/qingjian-team/qingjian/releases/tag/v0.4.1)。
- 工作目录基于官方 `upstream/main` commit [`0599cd3b3a6470d7f9c5bfe5108bf0a80a148803`](https://github.com/qingjian-team/qingjian/commit/0599cd3b3a6470d7f9c5bfe5108bf0a80a148803)，该提交位于 v0.4.1 之后，Cargo 元数据已进入 0.4.2-dev。它包含上游对渲染、下载和依赖的后续改动，因此不能称为 v0.4.1 的原样稳定快照。
- `UPSTREAM_COMMIT` 记录当前导入的上游 main；定时工作流通过 PR 合并后续 main 更新。

## 代码已实现

- Rust crate 直接装配官方 `Engine`、`Session`、本地词库、学习数据、云端预测与翻译、官方符号目录、剪贴板历史和同步服务。
- SwiftUI 主应用与 `UIInputViewController` 键盘扩展共享 Rust 静态库；工程最低部署版本为 iOS 26.0，Swift 6 严格并发检查开启。
- 键盘具有全拼和九宫格键位、候选横向列表、退格、空格、符号/Emoji 目录入口、中英文切换、空格左右滑动移动光标与基本触觉/声音开关。
- 工程接口可切换全拼、九宫格、双拼、大千注音和五笔；字典、统计、短语、词汇、主题等 Rust Store API 已暴露给 Swift。
- 主应用提供 API Key Keychain 存储、OpenAI-compatible Base URL/模型设置、模型列表查询、连通性测试，及翻译/流式润色/续写入口。
- 主应用提供前台局域网发现、手动 IP 配对、设备解绑、用户主动读取当前文字/图片剪贴板、自建 relay 入口；后台切换时停止同步。
- Rust 层提供 iOS 输入、Store 和 FFI 单元测试；`relay-server` 提供握手、字节转发与令牌拒绝测试。

## 尚未完成或尚未验证

- **完整 Apple app build 与模拟器运行尚未通过。** 当前开发机是 Windows；GitHub Actions 已验证 Rust Apple 静态库、XCFramework、XcodeGen 与 iOS 26 SDK，但模拟器选择步骤失败，Swift 6 编译、App Group 和 IPA 结构仍待下一次 run 验证。
- **没有 iPhone/iPad 真机测试。** 键盘性能、系统回收恢复、屏幕旋转、App Group 权限、AI 网络与外接键盘行为仍待真机确认。
- 键盘 UI 目前是可输入的基础键盘壳，尚未完整移植 Android 的长按弹层、滑行、Shift 三态、九宫格/五笔专用布局、候选释义与完整工具栏。
- 小鹤双拼可由 Rust Core 处理；设置界面当前只给出 Core 返回的方案选择，其他官方方案尚未逐一验证。
- 上游可用的词库与随包 `zhangju-lite` 三元语言模型通过校验后打包。iOS 包尚未下载/分发知意或含章·通变 Transformer 权重；Rust 的神经模型 FFI 存在，但缺少实际模型包与设备测试，不能宣称 iOS 神经推理已可用。
- 词库导入/导出、备份恢复、完整统计/词汇/短语管理、多语言释义浏览、语音识别、翻译服务模型流式处理等 Swift 页面仍未完成。
- 剪贴板同步使用官方 Noise/SPAKE2 协议的 Rust 代码；iOS 的 LAN 发现通过 Apple Bonjour 服务 API 注册和浏览。relay server 的跨平台握手、掉线重连、图片同步和多设备循环防护尚无端到端集成测试。iOS 不提供后台持续同步。
- AI 连通性/模型列表/流式调用尚未对真实 OpenAI、Groq、OpenRouter、DeepSeek 或 Ollama endpoint 实测；密码框/私密输入保护需系统验证。
- 无应用截图、性能基准或真机电池数据；不会用示意图冒充。

## 验证记录

截至当前工作树：

- `cargo check -p qingjian-ios --offline`：通过。
- `cargo test -p qingjian-ios -p qingjian-clipboard-relay --offline --locked`：31 个 iOS 核心测试与 2 个 relay 测试通过，0 failed。
- `cargo check -p qingjian-clipboard-relay --offline`：通过。
- `cargo test -p qingjian-clipboard-relay --offline --locked`：2 passed，0 failed。
- [GitHub Actions run 49288492192](https://github.com/jiajia2222/Qingjian-iOS/actions/runs/49288492192)：Xcode 26.6 与 iOS 26 SDK 检查、Rust 测试、官方数据校验、iOS 真机和模拟器 ARM64 Release 库编译、XCFramework 生成、XcodeGen 工程生成均通过。
- 该 Actions run 在模拟器选择步骤失败：runner 已找到 iOS 26 iPhone simulator，但步骤把说明文字误写入 `$GITHUB_ENV`。未进入 Swift 编译、模拟器测试或 IPA 打包；正在修复并重跑。
- iPhone/iPad 真机：未测试。IPA 与 GitHub Release：尚未生成。

每次 Actions 成功后请更新本页，把本地历史检查和本次真实 Apple 构建结果分开记录。
