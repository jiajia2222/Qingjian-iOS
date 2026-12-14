# 安全政策 / Security Policy

## 支持的版本

青简还在测试阶段，只修最新版本：

| 版本 | 支持 |
|---|---|
| 最新的 0.1.x | ✅ |
| 更早 | ❌，请升级 |

## 报告漏洞

**不要在公开 issue 里写漏洞细节。** 请用 GitHub 的私密漏洞报告：仓库页面「Security」→「Report a vulnerability」。

收到后 3 天内回复，确认后在下一个版本修复并在更新日志里致谢（除非你不愿意署名）；不算漏洞的会说明原因。

输入法能看到你敲的每一个键，所以我们特别在意这些：

- 敲的内容外泄：日志、诊断信息、云端请求里出现不该出现的输入；密码框（Secure Input）里仍在组句或发请求。
- 密钥：`.env` / 配置里的 API 密钥被写进日志、诊断信息或别的文件。
- 安装包完整性：Release 上的 pkg 与 `SHA256SUMS`、`releases.json` 里的哈希对不上，或签名有问题。
- 解析崩溃：恶意构造的词库文件（TSV、Rime yaml、`.qj`）、配置文件或云端返回让输入法崩溃或越界。

不在范围内：需要本机管理员权限或物理接触才能利用的问题；你自己填写的 AI 服务商那一侧的问题。

---

**English.** Qingjian is in beta; only the latest 0.1.x release receives fixes. Please report vulnerabilities privately via
GitHub's "Report a vulnerability" (Security tab), not in public issues. Expect a reply within 3 days; confirmed issues are fixed
in the next release and credited in the changelog. An input method sees every keystroke, so we care most about keystroke leakage
(logs, diagnostics, cloud requests, Secure Input), API key exposure, installer integrity (pkg vs. `SHA256SUMS`), and crashes from
malformed dictionaries, config or cloud responses.

## iOS 社区移植

请不要在公开 Issue 中贴 API Key、签名证书、Provisioning Profile、剪贴板内容或用户输入日志。该移植尚处于开发阶段，没有安全审计或真机隐私评估。API Key 由系统 Keychain 保存；开启云端联想后，输入上下文会发送到用户配置的服务商。剪贴板同步使用青简同步核心的 Noise/SPAKE2 端到端加密；自建中继只应转发密文，部署者应设置访问令牌并限制服务端口。
