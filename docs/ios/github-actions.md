# GitHub Actions 构建

工作流在 `.github/workflows/build-ios.yml`，提交到 `main`、Pull Request、手动 dispatch 和 `ios-v*` 版本 tag 都会触发。

流水线会选择最新稳定 Xcode，检查 iOS SDK 不低于 26，安装 Rust stable 的 iOS device/simulator ARM64 targets，缓存 Cargo 与锁定数据，运行 Rust 单元测试，下载并校验上游词库/模型，构建两个 Rust 静态库，合并 XCFramework，生成 Xcode 工程，运行可用的 iOS 26+ iPhone 模拟器测试，然后关闭自动签名构建 App 与键盘扩展。

打包步骤检查主应用和 `QingjianKeyboard.appex`、`MinimumOSVersion=26.0`、ARM64 架构与 ZIP 中扩展路径，并生成 `Qingjian-iOS-unsigned.ipa` 和 `SHA256SUMS.txt`。普通构建上传 Actions Artifact；推送 `ios-v0.1.0` 这类 tag 且所有 build/test/IPA 检查成功后，release job 才会创建或更新 GitHub Release。

## 手动触发与下载

1. 打开仓库 **Actions → Build iOS → Run workflow**。
2. 选择要构建的分支并等待模拟器测试与 IPA 检查结束。
3. 在成功的 run 页面下载 `qingjian-ios-unsigned` Artifact。
4. 版本发布时推送 `ios-vX.Y.Z` tag；签名与安装见 [教程](installation.md)。

工作流不读取签名证书或 API Key Secrets。IPA 为未签名包，不能把构建成功解释为可直接安装。当前流程未成功运行前，本仓库没有已验证 IPA 或 Release。
