---
name: dev-workflow
description: 开发任务工作流，涵盖 Worktree、Commit、PR 规范；任务开始即变更操作开始前必须使用。
---

## 1. 补充必要上下文

- 使用 `project-explore-guide` Skill 熟悉项目结构。
- 列出 `rules/` 文件名，按需查看可能会涉及的架构约束。
- 遵循 [development-standards.md](../../../docs/rules/development-standards.md) 与 [testing-strategy.md](../../../docs/architecture/testing-strategy.md) 开发。

## 2. Clean-Room 黑盒 ATDD 与测试分级

任何功能变更或重构必须在写业务代码前先立红灯测试，并严格遵守 Testing Trophy 分层去重边界：

1. **先黑盒红灯**：依据外部规格或 `agent-browser` 抽取的基线预言机编写黑盒验收、UI 五态与几何不变量测试，严禁先看实现再凑用例。
2. **先修根因**：优先用 DMMF 封闭枚举状态核与 `ast-grep` 规则根治整类缺陷，严禁削弱黑盒断言换取通过。
3. **测试去重与提速**：纯数学/状态核留在底层（`proptest`、`Kani`、`cargo-mutants`）；无头测试强制使用虚拟时钟（`Clock::manual`）；真机仅测 GPU、原生命中链、硬件帧率与 `ffmpeg` 时序防闪屏，视觉与人工验证作为最后防线。

## 3. 确认协作方式

当多 Agent 并行开发时，必须创建 worktree：

```sh
git worktree add -b <type>/<topic> ../.worktrees/<topic> origin/main
```

## Commit 规范

请频繁提交小而可独立合并的 Commit，严禁集中式大 Commit。

遵循 Conventional Commits 与 Semantic Versioning 规范，使用中文编写：

```text
<type>(<scope>): <动词开头的祈使短语，概括变更意图；严禁含有细节>

<可选正文：仅当变更缘由难从代码差异自明时补充>
```

- 破坏性变更统一在作用域后标注感叹号 `<type>(<scope>)!:`。
- `feat`、`fix` 与破坏性变更会自动触发 `release-please` 创建或更新 Release PR。

## PR 规范

- PR 标题同 Commit 规范。
- 正文参考 `pull_request_template.md`。
- 执行 `gh pr merge --auto` 进入 marge queue，使用 `gh event listen` 监听结果，使用完毕后销毁。
