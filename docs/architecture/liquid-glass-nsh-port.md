# Liquid Glass 原生 NSH 移植：决策记录、执行路径与工程复盘

本文档遵循 **Google Design Doc**、**MADR（Markdown Architectural Decision Records）** 与 **Google SRE Blameless Postmortem** 三合一方法论编写，记录我们将 `bilalgursen/liquid-glass` 1:1 移植到纯 Rust Native Shell（NSH 0.9.0）时的方案权衡、验证工具链选型、分阶段执行顺序以及实战复盘，供后续同类跨平台 UI 移植任务直接复用。

---

## 1. 目标约束与总体方法论

本次任务的核心矛盾在于**“真 1:1 视觉/动效保真”**与**“跨平台原生 ~120fps 性能”**同时成立：原版是 WebGL2 + DOM 离屏快照 + JS 弹簧循环，而目标是零 JS 运行时的纯 Rust NSH 客户端（覆盖 macOS / Windows / Linux / iOS / Android / Web）。

围绕这一矛盾，我们遵循仓库的**信任倒金字塔（Codebase → Static Analysis → Verification → Prose）**与**先基线后实现（Baseline-First Porting）**原则推进：在写第一行移植代码前，先用一手源码和真机基线把“未知”消灭掉。

```mermaid
flowchart LR
    P0["Phase 0: 并行情报与基线\nnsh-shadcn 经验 / 官网真机基线 / NSH 源码直读"]
    P1["Phase 1: 底座冻结与桩声明\n5 WGSL + 20 弹簧 + 22 模块边界"]
    P2["Phase 2: 4 路隔离并发开发\nworkspace share 零冲突落地"]
    P3["Phase 3: 21 瓦片集成与无头回归\n暴露并热修首帧空跑弹簧"]
    P4["Phase 4: 真机 Metal 视觉与帧率验收\n拼图对比 + RMSE + 逐项定级 P0/P1"]
    P5["Phase 5: 闭环修复、复验与跨平台 CI 合并"]

    P0 --> P1 --> P2 --> P3 --> P4 --> P5
```

---

## 2. 关键架构决策记录（MADR）

### ADR-01：玻璃折射渲染路径选型

- **背景**：Web 版靠 `dom-snapshot.ts` 将 DOM 重绘到 2D Canvas 再上传 WebGL2 纹理，跨平台迁移到原生 NSH 后不存在 DOM。
- **备选方案**：
  1. 仅用平台自带毛玻璃（如 macOS `NSVisualEffectView`）：无法复刻自定义 SDF 融合水滴、色散折射、指针光斑与跨平台一致外观。
  2. `nsh-gpu`（`gpu_view`）自建独立 wgpu 渲染管线：无法直接读取兄弟原生视图的背景内容。
  3. **采用方案：NSH 0.9.0 原生 WGSL 着色器（`shader()` + `sample_backdrop(uv)`）**：直读 NSH 源码确认 macOS（Metal + 零拷贝 `IOSurface`）、Windows（DX12/D2D1 共享纹理）、Linux（GTK4）、iOS、Android、Web（Naga 转 GLSL ES 3.00）全平台原生实现背景采样，且 `naga 29` 可在无头 `ubuntu-latest` CI 的单元测试中直接做 WGSL 编译与 uniform 反射校验。
- **代价与配套规避**：
  - NSH 0.9.0 的 `ShaderRole::Fill` 在 macOS 上设置 `max_sample_offset > 0` 会导致图层被压扁 → 改为在非裁切宿主内挂载负内边距（`-pad`）的 `absolute` underlay，将 `overflow` 恒定保持为 `0`。
  - 输入纹理无硬件 mipmap（`mip_level_count == 1`） → 用交错梯度噪声（IGN）旋转的黄金角 Vogel 圆盘采样替代 `textureLoad`。

### ADR-02：全屏转场架构（从单槽位 `ScreenTransition` 演进到三层嵌套 `shader_transition()`）

- **初版决策**：因 Windows/Linux 仅支持单个根 `screen_transition()` 槽位，初版在根部挂载单个 `screen_transition()`，通过信号切换主题扫屏、波浪转场和轻提示吸附三套着色器。
- **真机实测推翻**：macOS 真机抓拍发现点击主题切换后窗口整整黑屏 2.2s；直查 `nsh-platform-macos-0.9.0/src/shader.rs` 定位到平台 bug——`ScreenTransition` 挂载时漏调 `sync_size`，且 `resized()` 跳过屏幕着色器，导致画布尺寸永远是 `0×0` 而子视图已被隐藏。同时动态换着色器触发了 11 条 uniform 不匹配警告。
- **最终决策**：改为**三层嵌套的 `shader_transition()`** 包裹根内容（外层 Theme Band 2200ms、中层 Distortion Wave 1200ms、内层 Toast Gather 900ms）。静止态零重绘开销，彻底消除黑屏、清零 uniform 告警，并让三类转场拥有各自精确的原生时长。

### ADR-03：动画驱动模型与“静止零开销（Free at rest）”

- **决策**：全部 20 组 `omega/zeta` 弹簧按 $k = \omega^2, c = 2\zeta\omega$ 映射到 NSH 原生 `AnimatedValue` + `Spring`（运行在 UI/GPU 线程，不占 Rust 引擎帧回调）；全部 5 个 WGSL 着色器禁止引用 `nsh.time`，确保 `shader.animated() == false`（静止态驱动进入 `Drive::Idle`）。
- **验证反哺**：高 DPR（2880×1800）实测显示 `distortion_wave_sweep.wgsl` 的 5 通道 × 16-tap 采样（单像素 80 次纹理读）会将帧率压低到 6–29 FPS；据此重构为波浪带外单采样早退（跳过约 75% 像素）+ 带内 5-tap 模糊 + 2-tap RGB 色散偏移，降低纹理带宽一个数量级。

### ADR-04：验证工具链与 1:1 验收方法论

纯无头测试（`nsh_testing::Headless`）能证明状态机和无障碍树正确，但**完全看不到像素、遮挡、对比度、着色器黑屏和真实帧率**。因此我们设计了四层互补验证漏斗：

| 验证层级 | 选定工具与命令 | 验证目标 | 为什么必须选它 |
| --- | --- | --- | --- |
| 静态与着色器门禁 | `mise run check`（`fmt` / `ast-grep` / `clippy -D warnings` / `naga` 单测） | 代码规范、零 `unsafe`/`unwrap`、5 个 WGSL 语法与 uniform 反射 | 编译期与无头 CI 毫秒级拦截结构与着色器回归 |
| 原版 Web 基线采集 | `agent-browser`（1440×900@2×）+ 原仓库 `perf/kit/measure.mjs` + `rAF` 埋点 | 原版亮暗色布局像素、21 瓦片交互态、120Hz 帧率基线 | 用真实运行的生产包做黄金标准，不凭静态源码猜测 |
| 原生真机回归与性能 | `nsh test --target macos --release` + `--fps -v` + `--trace` + `screencapture` + `nsh package` | Metal 真机渲染、真实键鼠交互、逐秒 FPS/CPU/GPU/内存、18MB `.app` 打包 | 唯一能暴露 `ScreenTransition` 黑屏、暗色反白、弹窗折叠和真实 GPU 帧耗的手段 |
| 视觉对比与动效呈现 | Pillow 帧序列拼图（Contact Sheet / Filmstrip）+ 逐像素 RMSE | 2×2 首屏对比、6 帧扫屏分镜、20 态交互长图、全页 14 段滚屏 | 避免逐张读图浪费上下文 Token，同时让动效过程和二级操作在 PR 中一图看清 |

---

## 3. 分阶段执行顺序与演进脉络

1. **Phase 0（三路并行前置调研，不写一行业务代码）**：
   - 派 `nsh-shadcn-analyst`（Hydrogen）拆解 `caoxing9/nsh-shadcn` 沉淀 [nsh-shadcn-migration.md](../guides/nsh-shadcn-migration.md)（提前避开 `nsh-base` 弹窗点击吞噬、`translate` 命中框偏移等陷阱）。
   - 派 `baseline-runner`（Hydrogen）跑起 `bilalgursen/liquid-glass` 生产包，采集 1440×900@2× 亮暗色全貌、120Hz 帧率基线和 4 张拼图长图。
   - 派 `shader-architect`（Neon）直读 `nsh-core`/`nsh-engine`/`nsh-platform-*` 源码，产出着色器与弹簧架构蓝图。
2. **Phase 1（工作区重建与公共底座冻结）**：
   - 删除 `nsh init` 骨架，重建 `client/{shared,pages,app}` 与 `client/DESIGN.md`，通过 `mise run audit` 锁定 `wgpu`/`naga` 依赖。
   - 一次性落地 `tokens`、`motion`、5 个 `.wgsl`、`sweep`、`icons`、`glass_layer`、`control_lens`，并**预先在 `ui.rs` 声明全部 22 个空模块桩**——确保后续并行开发零合并冲突。
3. **Phase 2（4 路 `workspace: "share"` 隔离并发实现）**：
   - `ui-core`（8 个核心表面与动作组件）、`ui-controls`（7 个表单与滑块控件）、`ui-overlays`（7 个浮层/弹窗/轻提示）、`docs-shell`（`/docs` 完整三栏外壳与 `render_tile_demo` 插槽）各自在独立 worktree 中编译、测试并通过 `mise run check`，主代理依次 `cherry-pick` 合入，**0 冲突**。
4. **Phase 3（双路接入 21 个实时瓦片与首帧空跑热修）**：
   - `demos-part1`（`#00..#10`）与 `demos-part2`（`#11..#20`）并行接入真实交互演示。
   - 联调阶段 `nsh-app-taitide-ui` 的 `Copy page` 测试直接反揪出 `GlassActionButton`（2.0s）和 `GlassSearch`（1.73s）在首次挂载时误触发弹簧的隐蔽缺陷；主代理在主干热修后子 worktree `rebase` 吸收，87/87 无头测试全绿。
5. **Phase 4（macOS Metal Release 真机验收与定级）**：
   - 运行真机全量交互、滚屏与 `--fps` 实测，并拼接 2×2 首屏对比图、6 帧扫屏分镜与 20 态交互长图。
   - 首轮即达成 Light `95.26%` / Dark `95.07%` 像素重合度与 `26.85 ms` 启动速度（较 Web LCP `1896 ms` 快约 70×），同时准确拦截 4 个 P0 缺陷（`ScreenTransition` 黑屏、暗色玻璃反白、Markdown 弹窗高度塌陷、`GlassInputError` 不可见）与 6 个 P1 项。
6. **Phase 5（双路清零 P0/P1 → 第二轮真机复验 → 信任倒金字塔补全 → 跨平台 CI 合并）**：
   - `fix-shaders-ui` 与 `fix-pages` 并行清零 4 个 P0 与核心 P1/P2，二轮真机复验实现明暗 Hero **96.40% / 96.32%** 像素重合、全屏扫屏与波纹转场零黑屏、运行时零告警及 18 MB `.app` 独立打包。
   - 同步补齐信任倒金字塔 Layer 2（`rules/nsh/*.yml` 三条 `ast-grep` 静态防线）与 Layer 3（`proptest` 属性测试、`insta` 着色器/令牌/目录快照契约、24 组合无头环境矩阵、`Headless::work_counts()` 渲染开销门禁、全 21 瓦片黑盒端到端验收测试与零等待原生 `App.test.tsx`），全仓测试提升至 **120/120 项 Rust 测试 + 3/3 项真机原生验收测试**。

---

## 4. 视觉、性能与渲染开销终版基准对照

实测环境：macOS arm64，`1440 × 900` pt（`2880 × 1800` px @ `2×` DPR），原生端使用 `nsh test --target macos --release --fps -v` 与 `nsh package client/app --target macos`。

| 场景 | 原版 Web（Chromium 1440×900@2×） | 原生 NSH 首轮实测 | 原生 NSH 终版复验（macOS Metal Release） |
| --- | --- | --- | --- |
| 首次挂载 / 首帧耗时 | LCP `1896 ms` / TBT `808 ms` / `firstGlass 3160 ms` | `26.85 ms`（1406 节点） | 引擎挂载 `26.85 ms`；Metal Release 首帧 drain **`50.88–56.85 ms`**（较 Web LCP 快约 **33–70×**） |
| 首屏像素重合度（Δ≤15 / RMSE） | 基准 `100%` | Light `95.26%` (`23.77`) / Dark `95.07%` (`26.58`) | **Light `96.40%` (`RMSE 22.33`) / Dark `96.32%` (`RMSE 21.33`)** |
| 静止空闲（顶部 4.5s） | `119.8 FPS`（离屏 `idle.raf=0`） | `59 FPS`，`0.58 ms`，`GPU 0%`，`95 MB` | **`59/120 FPS`**，`frame_avg 0.56–0.85 ms`，`commits 0`，`cpu 6–10%`，**`GPU 0%`**，`118 MB` |
| 全页滚动（21 实时瓦片） | `100.6 FPS`（`max 137.90 ms`） | `59 FPS`（`max 20.91 ms`，`GPU 1–5%`） | **`58–60/120 FPS`**，`frame_avg 0.65–4.40 ms`，`max 33.25 ms`（较 Web 峰值降 **4.1×**），`GPU 0–6%` |
| 高频玻璃交互（`Play` / `Tabs`） | `116.0–118.7 FPS`（`max 29.50 ms`） | `59–60 FPS`（`max 23.04 ms`，`GPU 2–7%`） | **`59–60/120 FPS`**，`Play` `frame_avg 0.72–1.14 ms` (`max 9.94 ms`)，`Tabs` `max 22.60 ms`，`GPU 0–4%` |
| 主题切换扫屏转场（`2.2s`） | `109.9 FPS`（`max 59.20 ms`） | 首轮黑屏（`ScreenTransition` bug） | **`42 → 53 → 59/120 FPS`**，`GPU 0–15%`，**零黑屏**，紫红橙光学折射带平滑扫过 |
| 波浪全屏转场（`Deploy` / `Pay now`） | 无独立数据 | 首轮持续 `6–33 FPS`（80 fetches/px） | 稳态 **`50–60/120 FPS`**，`p50 1.14–1.29 ms`，**`GPU 1–4%`**（转场首帧单次 `snapshot_view` 抓图耗时 `118–361 ms`，非着色器逐帧开销） |
| 轻提示吸附转场（`Notify`, `0.9s`） | 无独立数据 | 未单独隔离 | **`22 → 52 → 60/120 FPS`**，`p50 1.36–1.68 ms`，`GPU 2–4%` |
| 运行时日志告警审计 | — | `3×` `<mask>` + `11×` Uniforms + `2×` 字体 | **全部 `0` 告警**（`0` `<mask>`、`0` Uniforms、`0` 缺失字体、`0` 运行时 warn/error） |
| 独立打包体积（macOS `.app`） | — | `18 MB` | **`18 MB`**（`LiquidGlassUI` 二进制 `18.96 MB`） |

### 4.1 确定性渲染开销门禁（`Headless::work_counts()`）

在 `Clock::manual` + `reduce_motion = true`（`1440 × 900`）下已固化进 CI 的渲染预算：

| 操作 | 实测开销 | CI 硬门禁预算 | 防止回归类型 |
| --- | --- | --- | --- |
| 稳态空闲（`2s + 3s`） | `0 commits / 0 mount_items / 0 layouts` | `== 0 / 0 / 0` | 防止首帧空跑弹簧或离屏信号抖动 |
| 点击 `#00 Play` | `2 commits / 161 mount_items / 38 layouts / 2 text_measures` | `≤ 4 / ≤ 220 / ≤ 80 / ≤ 6`（且 `< 10%` 整页挂载） | 防止局部点击误触发整页重挂载 |
| 切换明暗主题 | `2 commits / 769 mount_items / 47 layouts / 0 text_measures` | `≤ 4 / ≤ 1024 / ≤ 120 / ≤ 4` | 防止主题切换退化为全树重建 |

### 4.2 真机视觉拼图证据

![Hero 明暗 2x2 像素对比](assets/liquid-glass/compare-hero-light-dark.webp)

![全屏扫屏、波浪与轻提示吸附实拍分镜](assets/liquid-glass/filmstrip-theme-sweep.webp)

![核心二级交互 2x4 拼图验收](assets/liquid-glass/filmstrip-interactions.webp)

![21 实时瓦片亮色全页 14 段滚屏](assets/liquid-glass/tiles-light-bands.webp)

![21 实时瓦片暗色全页 14 段滚屏](assets/liquid-glass/tiles-dark-bands.webp)

---

## 5. 无指责复盘（Blameless Postmortem）与可优化项

### 5.1 做得对的高杠杆实践

- **模块边界预声明 + `workspace: "share"`**：在 Phase 1 预建 22 个模块桩和 `render_tile_demo` 分发钩子后，Phase 2 的 4 路并发与 Phase 3 的 2 路并发实现了 **0 合并冲突**，累计产出近两万行严格通过 `clippy -D warnings` 的代码。
- **直读底层源码而非猜文档**：提前读 `nsh-core-0.9.0` 源码直接避开了 `Fill` 图层 `max_sample_offset` 压扁、无 mipmap 和 Naga `fwidth` 三个必踩深坑。
- **帧序列拼图（Contact Sheet / Filmstrip）验收**：将 50+ 张零散截图拼成 5 张带标注长图，主代理一眼定位出暗色反白、网格硬边、弹窗塌陷、错误胶囊缺失和扫屏黑屏，Token 消耗降低约 80%。

### 5.2 暴露出的失误与根因

1. **未落实 ATDD（验收测试先行）与 Testing Trophy 前置建制（流程失误）**：本次实际走成了“先写实现 + 伴随单测 + 事后用临时脚本真机验收”，既没有在写组件前先钉死黑盒端到端验收契约，也没有第一时间把踩出的 NSH 坑下沉到 `ast-grep` 静态规则（Layer 2）与 `proptest`/`insta`/`work_counts()` 动态防线（Layer 3），导致复验前才被用户点出缺口并返工补齐。
2. **过早销毁可复用子代理，丢失 Prompt Cache（编排失误）**：首轮 `qa-macos` 完成后立刻执行了 `kill`，而几分钟后必然要跑第二轮复验。Swarm 的 `waiting` 状态不消耗额度，过早销毁白白丢掉了测试脚本上下文与 KV Cache。
3. **架构期未跑“最小真机烟雾探针”**：`shader-architect` 靠静态读码确认了 `ScreenTransition` 的 API 存在，却漏看了 `nsh-platform-macos` 的 `set()` 漏调 `sync_size`，直到 Phase 4 才暴露 2.2s 黑屏。对关键图形特性，应在 Phase 1 结束前用 1 个 30 秒真机探针验证首帧输出。
4. **子代理回执未强制要求沉淀摩擦与决策**：只有遇阻或架构代理主动汇报了坑点，顺利完工的组件代理没有把实现中顺手绕过的 API 摩擦回传给主代理，导致隐性经验流失。
5. **额度边界与命令网关纪律**：早期任务提示直接提及底层 `hk`，后统一收敛至 `mise run`；此外遇到模型额度告警时应主动告知用户而非私自切换第三方模型。

### 5.3 反哺到 Skill 与工作流的改进清单

| 目标 Skill / 规则 | 具体优化项 |
| --- | --- |
| `dev-workflow` | ① **强制 ATDD 门禁**：任何功能/移植任务必须先落黑盒验收测试骨架与属性/快照契约，再进入实现阶段；② 明确 **Testing Trophy 交付清单**（`ast-grep` 项目规则 + `proptest` 属性测试 + `insta` 结构快照 + 零 `sleep` `Clock::manual` 端到端验收 + `work_counts()` 预算 + 原生 `App.test.tsx`）；③ 补充多 worktree 并发时的“主干热修 → 子分支 `rebase`”规程与 UI PR 拼图验收标准。 |
| `subagent-prompting` | ① 强制回执增加 `Decisions & Friction` 节；② 明确可复用代理（如 QA、同域修复）保持 `waiting` 态复用 Prompt Cache，直至 PR 合并再清理；③ 明确绑定仓库统一命令网关（`mise run`），并在额度不足时上报主代理与用户而非私自换模。 |
| `nsh` / `nsh-design-guides` | ① 沉淀 NSH 0.9.0 WGSL 实操红线（负内边距替代 `Fill` overflow、`shader_transition()` 替代 macOS `ScreenTransition`、`dark()` + `backdrop_epoch` 触发暗色背景重采样、静止首帧 `.set()` 快照对齐）；② 记录 `nsh test --target macos` 避坑（`--fps` HUD 遮挡右上角热区、`waitFor(..., { state: "gone" })` 等）。 |

---

## 6. 1:1 复刻完成后的 UX 演进决策建议（供后续拍板）

本 PR 严格以 1:1 复刻 `/docs` 为验收基线；合并后若推进为 Taitide 产品级设计系统，结合 `ui-ux-guide` 建议评估：

1. **离屏循环动画自动休眠**：基于视口可见性暂停离屏的 `GlassBadge` 与 `GlassCard` 跑马灯，将顶部静止态从 59 FPS / ~8% CPU 压低到真正的 0 FPS / <1% CPU。
2. **桌面端原生菜单栏与 `⌘K` 快捷键闭环**：接入 `set_application_menu` 与全局快捷键唤醒组件搜索/侧边栏导航。
3. **移动端触控与 Sheet 深度适配**：为 iOS/Android 补齐小图标 44pt/48dp `hit_slop` 扩展与原生 Sheet 交互。
4. **向上游 `longbridge/nsh` 提交 `ScreenTransition` 修复 PR**：整理 `nsh-platform-macos` `sync_size` 最小复现并贡献上游修复。
