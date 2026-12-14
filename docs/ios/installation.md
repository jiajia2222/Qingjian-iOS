# 安装与自签

GitHub Actions 生成的是**未签名 IPA**。iOS 不会把未签名 IPA 当作可安装应用；安装前需要用自己的 Apple 开发身份签名，并确保主应用与键盘扩展使用匹配的 App Group、Keychain access group 与 provisioning profile。

## 从源码用 Xcode 签名

1. 在 Mac 下载仓库并按 [本地构建](build.md) 准备词库与 Rust XCFramework。
2. 用 Xcode 打开 `apps/ios/Qingjian.xcodeproj`。
3. 在 `Qingjian` 和 `QingjianKeyboard` 两个 target 的 **Signing & Capabilities** 中选择自己的 Team。
4. 在 Apple 开发账户允许的情况下，给两个 target 登记同一个 App Group：`group.org.qingjian.ios.port`，以及同一个 Keychain access group。Xcode 签名时会按你的开发团队展开 `$(AppIdentifierPrefix)`；检查主应用和键盘扩展最终的 `QJKeychainAccessGroup` 值与 `keychain-access-groups` entitlement 一致。若通过外部工具重签 CI IPA，先将两个 Info.plist 中的占位符替换为 profile 的 `ApplicationIdentifierPrefix`，再把同一完整值写入两份 entitlement。若改 bundle ID，也按 [架构说明](architecture.md) 同步修改源码和 entitlement。
5. 选择自己的 iPhone/iPad，Run `Qingjian`。Xcode 会签名并安装主应用与嵌入的键盘扩展。
6. 在设备上进入 **设置 → 通用 → 键盘 → 键盘 → 添加新键盘**，添加“青简键盘”；按主应用首页指引开启 Allow Full Access。

Apple 免费 Personal Team 对 App Groups、签名有效期和安装数量可能有限制。若当前 Team 无法签发上述 entitlement，键盘扩展将无法读取共享词库；不要通过删除校验或改用私有 API 绕过。

## 给 CI IPA 自行签名

可以下载 Artifact 后使用你信任、且支持嵌入 App Extension 与 App Groups 的签名工具；按该工具的官方说明导入自己的证书/profile，并同时签名 `Payload/Qingjian.app` 与 `PlugIns/QingjianKeyboard.appex`。完成后重新检查两层 bundle 的签名和 entitlement。

未签名 IPA 不含个人证书。不要把 `.p12`、profile、API Key 或 relay token 上传到 Issue、PR、Artifact 或本仓库。
