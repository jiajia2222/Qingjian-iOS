# 剪贴板同步

## 运行边界

同步沿用上游 `qingjian-clipboard-sync` 的设备身份、配对、Noise 加密和历史复制协议。iOS 主应用必须保持前台；进入后台时应用会请求停止服务。iOS 键盘扩展不会在后台运行 relay，也不提供常驻剪贴板监听。

系统剪贴板读取由用户点按 **同步 → 读取并同步当前剪贴板** 触发，iOS 可能显示系统粘贴提示。同步收到的文字会显示在应用里，由用户点“复制收到的文字”写入系统剪贴板；不静默覆盖系统剪贴板。图片会加入本地历史并经上游同步协议发送，历史列表支持预览和由用户点按复制图片。

iOS 通过系统 Bonjour 服务发现 API 注册和浏览 `_qjclip._tcp`；Rust 端关闭需要原始组播 socket 的 `mdns-sd` 发现实现。系统仍会按 Apple 的本地网络权限提示请求访问。拒绝权限会限制 Bonjour 与局域网连接；手动输入 IP 和端口只绕过设备发现，不能绕过系统网络权限。

## 局域网配对

1. 在两台设备的青简中开启前台同步，并允许本地网络访问。
2. 一台设备点 **生成一次性配对码**，在另一台设备填写对方 IP:端口与配对码后点配对。
3. `附近设备` 来自 Bonjour 发现；已配对设备可解绑。
4. 两台设备保持青简主应用前台，点按同步剪贴板按钮录入需要同步的内容。

手动地址可填 IPv4 或 `[IPv6]:端口`。Tailscale、WireGuard 和 ZeroTier 等只要设备地址可互通，也可填其 IP。iOS 并不为这些 VPN 提供后台运行保证。

## 自建公网 relay

`relay-server/` 是独立 Rust TCP rendezvous 服务；它只负责 HOST/DIAL 配对并转发原始加密字节流。设备端的 `qj_clipboard_relay_*` 仍调用上游同步握手。relay 的 DNS 名称需先解析成 IPv4/IPv6，再填 `[IPv6]:端口` 或 `IPv4:端口`。

Docker Compose 部署：

```sh
cd relay-server
docker compose up -d --build
```

用环境变量 `RELAY_TOKEN` 配置共享令牌，再把 relay 地址与令牌填入应用。令牌在设备 Keychain 保存；服务器端令牌部署者需自行保护。同步的实际 iOS/Android/Windows/macOS 跨网互通尚未进行端到端验证。
