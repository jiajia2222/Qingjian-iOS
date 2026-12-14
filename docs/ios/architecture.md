# iOS 技术架构

```text
SwiftUI host app ── App Group / Keychain ── SwiftUI/UIKit keyboard extension
        │                                      │
        └──────── C ABI (QingjianCoreFFI) ─────┘
                             │
                qingjian-ios Rust static library
                             │
        upstream Engine / Session / Store / clipboard-sync
```

## 工程

- `apps/ios/core` 是 Rust crate，导出 C ABI 头文件 `include/qingjian_ios.h` 与模块映射。iOS ARM64 真机和 ARM64 模拟器静态库由 CI 合成 `QingjianCoreFFI.xcframework`。
- `apps/ios/Shared` 是主应用与键盘共用的 Swift 代码：Rust 引擎句柄、Rust 帧 JSON、App Group 路径和 Keychain。
- `apps/ios/App` 是 SwiftUI 主应用；`apps/ios/Keyboard` 是系统键盘扩展。XcodeGen 从 `apps/ios/project.yml` 生成工程。
- `apps/ios/Resources/Data` 由官方校验脚本从 `tools/release/dicts.lock`、`models.lock` 下载后暂存；生成的数据不提交 Git。

## 进程与存储

主应用和键盘扩展是不同进程，各自创建 Rust Engine/Session。词库和用户学习文件放在 `group.org.qingjian.ios.port` App Group；扩展需用户主动开启 Allow Full Access 才可访问该共享容器。AI API Key 与可选中继令牌放在 Keychain access group，不写入偏好设置或日志。

应用切到后台时会请求停止 Rust 同步服务。iOS 不允许用键盘扩展或普通应用维持任意长时间后台任务，因此不声称后台持续剪贴板同步。

## 输入路径

键盘触发 FFI 操作后，Rust `Session` 返回完整 `Frame` JSON；Swift 根据 `commit` 与 `replace` 调用系统 `textDocumentProxy`，并把 `preedit` 与横向候选显示在扩展视图中。输入法不使用系统私有 API，不替换官方 Core，也不把固定词表伪装成候选计算。

## UI 与资源

主应用使用系统 SwiftUI 导航、标签栏与 iOS 26 Glass API。键盘主体使用高对比系统动态颜色和轻量纯色按键，避免在触键路径上运行复杂玻璃合成。键盘布局应继续优先按输入速度、候选可读性和内存占用迭代。

## 隐私边界

- 本地拼音转换与词频学习默认在设备内完成。
- AI 联想必须显式开启；翻译、润色、续写由用户触发。网络目标来自用户配置。
- 剪贴板读取只在主应用前台由用户点按触发。同步只在主应用运行期间工作。
- iOS 使用 Foundation Bonjour 服务 API 注册和发现设备；Rust 的原始 `mdns-sd` 组播发现仅用于非 iOS 平台，避免要求额外的 Apple multicast entitlement。
- 自建 relay 只转发官方同步协议的端到端密文。
