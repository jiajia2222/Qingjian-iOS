# 本地构建

完整 iOS 构建必须在装有支持 iOS 26 SDK 的 macOS/Xcode 上执行。Windows 可以运行 Rust host 单元测试，但不能替代 Apple SDK、iOS Simulator 或真机验证。

## 依赖与数据

安装 Xcode、Rust stable、Python 3 和 XcodeGen：

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
brew install xcodegen
bash tools/release/data-fetch.sh --platform android
python3 tools/release/stage-ios-data.py
```

数据下载脚本按仓库中的锁文件校验 SHA-256。iOS 暂时沿用上游 Android 随包的 `zhangju-lite` 语言模型；这不等于 iOS Transformer 神经模型已完成。

## Rust XCFramework

```sh
cargo test -p qingjian-ios -p qingjian-clipboard-relay --locked
cargo build -p qingjian-ios --release --locked --target aarch64-apple-ios
cargo build -p qingjian-ios --release --locked --target aarch64-apple-ios-sim
xcodebuild -create-xcframework \
  -library target/aarch64-apple-ios/release/libqingjian_ios.a \
  -headers apps/ios/core/include \
  -library target/aarch64-apple-ios-sim/release/libqingjian_ios.a \
  -headers apps/ios/core/include \
  -output apps/ios/build/QingjianCoreFFI.xcframework
```

## Xcode 工程与模拟器

```sh
cd apps/ios
xcodegen generate --spec project.yml
xcodebuild -project Qingjian.xcodeproj -scheme Qingjian \
  -destination 'platform=iOS Simulator,name=iPhone 17' \
  -configuration Release CODE_SIGNING_ALLOWED=NO test
```

模拟器名称随 Xcode 运行时变化；先用 `xcrun simctl list devices available` 选一台 iOS 26 或更高版本设备。Release device build 由 GitHub Actions 完成，详情见 [自动构建](github-actions.md)。

## 自行签名

在 Xcode 的两个 target（`Qingjian` 与 `QingjianKeyboard`）中选择自己的 Team，登记并启用同一个 App Group 和共享 Keychain access group。检查已签名主应用与扩展的 `QJKeychainAccessGroup` Info 值和 `keychain-access-groups` entitlement 完全一致；CI 未签名 IPA 供外部重签时，需把 `$(AppIdentifierPrefix)` 替换为 profile 的 `ApplicationIdentifierPrefix`。若要更改 bundle identifier，请同步修改 `project.yml`、两个 Info.plist、entitlements 和 `QingjianPaths.appGroup`。没有匹配 provisioning profile 的 App Group entitlement 时，键盘无法读取共享词库。

Xcode 需给主应用与键盘扩展分别签名。签名后先在自己的设备上启用键盘，再检查 Settings 中 Allow Full Access。签名和 entitlement 是否被 provisioning profile 允许由 Apple 开发账户决定。
