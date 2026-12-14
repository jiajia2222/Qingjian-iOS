# 贡献指南

这是青简的非官方 iOS 移植仓库。请先阅读上游 [开发约定](docs/contributing.md) 和 [架构说明](docs/design/architecture.md)，并在 Issue 或 PR 中说明改动属于 iOS 壳、Rust 核心桥接、自动构建还是文档。

## 开发要求

- 最低系统固定为 iOS 26 / iPadOS 26。不要加入旧系统降级分支或私有 API。
- 键盘输入必须调用青简 Rust Engine/Session；不要用固定候选或其他输入引擎代替。
- API Key 放 Keychain。默认离线；任何向用户配置服务发送文本的入口都要由用户主动开启或点按。
- 系统剪贴板只能在应用前台、用户明确操作时读取。不要增加后台轮询或声称后台持续同步。
- Swift 使用 Swift 6 严格并发；改动 Rust API 时同步更新 `apps/ios/core/include/qingjian_ios.h`。
- 新数据源、模型或依赖必须说明许可证、校验来源和大小，并更新数据来源文档。

## 验证

在 macOS、Rust stable 与带 iOS 26 SDK 的 Xcode 上：

```sh
cargo fmt --manifest-path apps/ios/core/Cargo.toml --check
cargo test -p qingjian-ios -p qingjian-clipboard-relay --locked
```

完整的 Apple 构建、模拟器测试和 IPA 检查步骤见 [本地构建](docs/ios/build.md)。PR 描述应分别写清已运行的 Rust、模拟器和真机验证；没有运行的项目标为未验证。

## Pull request

- 小范围提交，保留上游版权与贡献者记录。
- 不提交签名证书、Provisioning Profile、API Key、用户数据、派生 IPA 或生成的 Xcode 工程。
- 不直接把 iOS 专属改动推回官方上游；要上游化的通用 Rust 改动先按上游流程单独提案。
