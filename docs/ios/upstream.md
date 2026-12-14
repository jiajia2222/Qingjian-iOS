# 上游同步

`UPSTREAM_COMMIT` 记录此移植最近一次导入的 `qingjian-team/qingjian` main commit。`.github/workflows/upstream-check.yml` 每周检查并在有新提交时，把上游 main merge 到独立分支，创建同步 PR，然后手动 dispatch iOS 构建工作流。

PR 必须通过 Rust 测试、Xcode 模拟器测试和 IPA 扩展/系统版本检查后再由维护者合并。工作流不会直接推送或覆盖 iOS 移植文件，也不会自动合并 PR。若上游与移植代码冲突，工作流会失败并留下准确日志；维护者需人工解决冲突并保留 iOS 修改。

截至初始快照，官方最新稳定发布为 v0.4.1，但仓库源代码取自其后的 `main` commit `0599cd3b3a6470d7f9c5bfe5108bf0a80a148803`，上游已进入 0.4.2-dev。上游后续更新可能带来未稳定功能，PR 描述必须标清具体 commit 与兼容性结果。
