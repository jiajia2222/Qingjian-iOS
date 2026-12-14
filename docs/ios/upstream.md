# 上游同步

`UPSTREAM_COMMIT` 记录此移植最近一次导入的 `qingjian-team/qingjian` main commit。`.github/workflows/upstream-check.yml` 每周检查；发现新提交时，它把上游 main 合并到独立分支并创建同步 PR，然后针对同一提交 dispatch 仓库 CI、依赖审计和 iOS 构建。因为 PR 由 `GITHUB_TOKEN` 创建，GitHub 不会自动触发其它工作流，所以同步工作流会显式启动这三项检查。

`.github/workflows/upstream-auto-merge.yml` 只处理 `upstream-sync-*` 分支，并且仅在对应 commit 的仓库 CI、依赖审计、iOS 模拟器测试及 IPA 检查全部成功后合并 PR。任何检查失败或取消都会让 PR 保持打开，需维护者检查和解决；若 Git merge 冲突，检查工作流会在创建 PR 前中止并记录错误。同步使用 Git merge 保留 iOS 移植改动，不会直接覆盖 iOS 文件。

截至初始快照，官方最新稳定发布为 v0.4.1，但仓库源代码取自其后的 `main` commit `0599cd3b3a6470d7f9c5bfe5108bf0a80a148803`，上游已进入 0.4.2-dev。上游后续更新可能带来未稳定功能，PR 描述必须标清具体 commit 与兼容性结果。
