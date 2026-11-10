# 阅读路径

给要自己把这个仓库读懂的人。实现任务以 `docs/agents/phase2-tasks.md` 为准，词汇以 `CONTEXT.md` 为准。

| 顺序 | 文档 | 何时有 |
|---|---|---|
| 0 | [仓库地图与一次 Run](00-map.md) | 现在 |
| — | [术语表](glossary.md) | 现在 |
| 1 | [01-run-lifecycle.md](01-run-lifecycle.md) | 当前 H1 split 生产路径与验收边界 |
| 2 | [Environment、最终状态与 MCP 边界](02-environment-and-mcp.md) | 当前 Environment/MCP、final-check 与订单边界 |
| 3 | [接入你自己的 Agent](03-plug-in-your-agent.md) | 当前外部 Agent 契约、pi 适配器与失败分布 |
| 4 | [04-runner-lease-fencing.md](04-runner-lease-fencing.md) | 当前 lease/fencing、capability 与 ACK 清理 |
| 6 | [Trial group 与 pass^k](06-pass-k.md) | 当前 trial group、估计量、发布规则与组级验证 |
| 7 | [OTel GenAI 映射](07-otel-mapping.md) | 当前 span 映射、固定的规范 commit |

还没写的章节不要找，它们尚未落地。当前生产 Runner 使用独立 Environment/MCP 与注册 Agent；CP 独占评分和终态。`01` 与 `04` 区分已集成代码、host/PostgreSQL、标准镜像/named-volume 与最终 exact-payload 验收；真实 llama.cpp + PostgreSQL trace/分析已补齐，但保留实际模型失败；H1 本地完成不代表发布、hosted CI 或分析器准确率。H2 及后续章节不提前实施。

建议第一遍只读 `00-map.md`，并沿其中的函数打开代码。不要从 `docs/history/` 读起，那里是带日期的验收记录。

## 当前阶段:掌握核心

项目已功能冻结(见 [ADR-0015](../adr/0015-portfolio-positioning-and-feature-freeze.md))。接下来的目标不是加功能,而是作者亲手掌握核心路径。

核心四块与章节的对应:

| 核心 | 章节 |
|---|---|
| Run 生命周期 | [01](01-run-lifecycle.md) |
| Environment 与 Agent 的契约 | [02](02-environment-and-mcp.md)、[03](03-plug-in-your-agent.md) |
| 租约、fencing、崩溃恢复 | [04](04-runner-lease-fencing.md) |
| trial 与 pass^k | [06](06-pass-k.md) |

次要或实验性的部分(代码保留,不在核心路径内):失败分类、Policy 与 replay、OTel 导出(07)、前端。

掌握顺序:

1. 亲手把系统跑起来,跟着一次 Run 走完全程。
2. Rust 执行面(04)。
3. pass^k(06)。
4. Environment 与 Agent 的契约(02、03)。
5. Run 生命周期(01)。

每一块的验收有两条:能不看资料讲清楚;亲手改一处代码。检查点是 2027-01-09。

