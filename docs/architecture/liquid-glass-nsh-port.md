# Liquid Glass 原生 NSH 移植架构与工程复盘

本文档记录将 `bilalgursen/liquid-glass`（React + WebGL2 + DOM 快照）1:1 移植为纯 Rust Native Shell（NSH 0.9.0）跨平台原生组件库与 `/docs` 展示页的架构设计、底层着色器实战约束、性能基准对比、多代理协作复盘及 Skill 演进建议。

---

## 1. 整体架构与渲染管线

移植摒弃了 Web 端的 DOM 离屏快照（`dom-snapshot.ts`）与主线程 `requestAnimationFrame` 弹簧循环，直接建立在 NSH 0.9.0 的三层架构与原生 GPU 着色器管线之上：

```mermaid
flowchart TB
    subgraph App["client/app (nsh-app-taitide-ui)"]
        Root["App 根窗口 (1440x900)"]
        Sweep["SweepRoot (3 层独立 shader_transition)"]
    end

    subgraph Pages["client/pages (taitide-pages)"]
        Chrome["DocsShell / Header / Sidebar / TOC / Footer"]
        Grid["ComponentGrid (21 个实时交互组件瓦片)"]
    end

    subgraph Shared["client/shared (taitide-shared)"]
        UI["ui/ (22 个 Liquid Glass 原生组件)"]
        Engine["GlassLayer + ControlLens (AnimatedValue 弹簧图)"]
        Shaders["5 个 Naga 校验 WGSL 着色器"]
        Tokens["tokens / motion / icons / sweep"]
    end

    subgraph NSH["NSH 0.9.0 运行时"]
        Base["nsh-base (焦点 / 键盘 / 弹窗 / 无障碍)"]
        GPU["wgpu / Metal / DX12 / Vulkan / WebGL2"]
    end

    Root --> Sweep --> Chrome --> Grid --> UI
    UI --> Engine --> Shaders --> GPU
    UI --> Base
    UI --> Tokens
```

### 1.1 工作区职责切分

- **`client/shared`（`taitide-shared`）**：无业务依赖的原生 Liquid Glass 设计系统，包含语义令牌（`tokens.rs`）、20 组按 `k = ω²` / `c = 2ζω` 精确映射的原生弹簧（`motion.rs`）、5 个内嵌并通过 `naga 29` 编译期/单测反射校验的 WGSL 着色器（`shaders/`）、全局转场控制器（`sweep.rs`）、矢量图标与品牌标识（`icons/`）以及全部 22 个组件模块（`ui/`）。
- **`client/pages`（`taitide-pages`）**：1:1 复刻 `liquidglass.onemorethink.dev/docs` 的三栏文档外壳、顶栏滑动胶囊与 `Docs` 下拉面板、Copy Page 剪贴板图标切换、Markdown 预览弹窗、右侧目录跟随指示条、赞助商面板以及全部 21 个实时交互瓦片演示（`demos/part1` 与 `demos/part2`）。
- **`client/app`（`nsh-app-taitide-ui`）**：保持与 `mise run app` 及 `.github/workflows/release.yml` 跨平台打包脚本完全兼容的可执行入口，加载与官网亮暗色令牌 1:1 对应的 `theme.json`。

### 1.2 五个原生 WGSL 着色器

| 着色器文件 | 角色与输入 | 覆盖组件与能力 | 空闲开销（`animated()`） |
| --- | --- | --- | --- |
| `liquid_glass.wgsl` | `Fill` + `sample_backdrop` | Button、ActionButton（水滴 `smin` 融合）、ButtonGroup、Tabs 透镜、Badge、Card、SlideToConfirm、Select/Dropdown/Popover/Menu 粘连浮层、Search/Input 萌芽水滴、Dialog、Accordion、Toast | `false`（静止 0 次重绘） |
| `control_lens.wgsl` | `Fill` + `sample_backdrop` | Slider、Switch、Checkbox 的单 `press` 弹簧透镜形变 | `false` |
| `theme_band_sweep.wgsl` | `Transition` + `sample_from`/`sample_to` | 顶栏主题切换全屏向心聚拢、暗幕与余弦色带扫屏 | `false`（由 `nsh.progress` 驱动） |
| `distortion_wave_sweep.wgsl` | `Transition` + `sample_from`/`sample_to` | `ActionButton` / `Sweep` 的全屏 OKLab 折射色散波浪转场 | `false` |
| `gather_ripple.wgsl` | `Transition` + `sample_from`/`sample_to` | `Toast` 抵达时的全屏向心吸附与波纹释放 | `false` |

---

## 2. NSH 0.9.0 底层约束与实战红线

本次通过源码审计与 macOS Metal 真机实测，定位并解决了 7 处关键平台约束，后续在 NSH 上开发图形密集型 UI 可直接复用：

1. **`ShaderRole::Fill` 严禁设置 `max_sample_offset > 0`**：`nsh-platform-macos 0.9.0` 的 `decor.rs` 未按 overflow 扩展图层 frame，导致渲染结果被压扁，Windows/Linux 则直接裁切。统一改为在非裁切宿主内挂载负内边距（`-pad`）的 `absolute` `shader()` underlay（`overflow = 0`、`PointerEvents::None`），既给阴影、光晕、融合水滴留足外溢空间，又保证前景原生文字/SVG 保持 1× Retina 锐利渲染。
2. **输入纹理无硬件 mipmap（`mip_level_count == 1`）**：放弃 WebGL2 的 `textureLoad` 模糊，改用带交错梯度噪声（IGN）旋转的黄金角 Vogel 圆盘采样（锐利态 1 tap、轻柔边缘 5 tap、磨砂态 16 tap），并直接从扩展后的 `sample_backdrop` 采样边缘镜面反射，省去额外的 `uAround` 纹理。
3. **`ScreenTransition` 在 macOS 0.9.0 存在 `0×0` 黑屏缺陷**：`nsh-platform-macos 0.9.0` 挂载 `ShaderRole::ScreenTransition` 时未调用 `sync_size` 且 `resized()` 跳过屏幕着色器，造成 2.2s 全屏黑屏；同时 Windows/Linux 仅支持单根槽位。解法是在根部嵌套 3 层独立 `shader_transition()`（分别承载 Theme 2200ms、Wave 1200ms、Gather 900ms），彻底根治黑屏、消除跨着色器切换时的 uniform 不匹配告警，并让每类转场拥有精确时长。
4. **高 DPR 全屏波浪着色器带宽红线**：2880×1800 分辨率下，5 通道色散 × 16-tap 模糊会产生单像素 80 次纹理采样（每帧超 4 亿次），将 Metal 帧率拖至 6–29 FPS。通过波浪带外单采样早退（跳过约 75% 像素）+ 带内 5-tap Vogel 模糊 + 2-tap RGB 色散偏移，将纹理采样量压低一个数量级。
5. **Naga 29 校验与 `LiveNode` 存活边界**：禁止在分支后调用 `fwidth()`，统一使用 `1.0 / max(nsh.scale, 1.0)`；`struct Uniforms` 仅允许标量、`vec2f`/`vec3f`/`vec4f` 与 `array<vec4f, N>`；所有动画驱动的 uniform 必须声明为顶层独立 `f32` 字段以保留 `AnimatedValue` 的 `LiveNode` 绑定。
6. **守住“静止零开销（Free at rest）”**：全部着色器禁止读取 `nsh.time`；组件 `on_layout` 与初始关闭态 `effect` 必须使用 `.set(...)` 快照对齐而非启动弹簧——本次集成测试直接揪出 `GlassActionButton`（首帧误触 2.0s `DROPLET_OUT`）与 `GlassSearch`（首帧误触 1.73s 过阻尼高度弹簧）两处隐蔽空跑。
7. **SVG `<mask>` 与弹窗高度陷阱**：`core::svg::drawing` 不绘制 `<mask>`，背景 13×7 网格改用按中心径向距离计算每段 `stroke-opacity` 的纯矢量 `<line>` 实现平滑圆形淡出；居中模态框严禁依赖 `translate-[-50%]`（NSH 平移不更新命中框）且内部 `scroll().flex_1()` 所在容器必须给显式高度防止折叠为 `0 px`。

---

## 3. 1:1 视觉与性能基准对比

> 本节汇总原版官网（Chromium 1440×900 @ 2× DPR 生产静态包）与原生 NSH（macOS Metal Release 1440×900）的实测对照；终版复验数据将在第二轮真机复验完成后回填锁定。

| 测试场景 | 原版 Web（Chromium 1440×900@2×） | 原生 NSH 首轮实测（macOS Metal） | 原生 NSH 终版复验（待回填） |
| --- | --- | --- | --- |
| 首次挂载 / 启动耗时 | LCP `1896 ms` / TBT `808 ms` / `firstGlass 3160 ms` | **`26.85 ms`**（1406 节点，快约 70×） | 待复验 |
| 首屏像素重合度（Δ≤15） | 基准 100% | Light `95.26%` / Dark `95.07%`（受暗色按钮反白拖累） | 待复验 |
| 静止空闲（页面顶部） | `119.8 FPS`（离屏 `idle.raf=0`） | `59 FPS`，`frame 0.58 ms`，`commits 0`，`GPU 0%`，`95 MB` | 待复验 |
| 全页滚动（21 个实时瓦片） | `100.6 FPS`（`max 137.9 ms`） | `59 FPS`（`frame 1.17–4.93 ms`，`max 20.91 ms`，`GPU 1–5%`） | 待复验 |
| 高频玻璃交互（Play/Tabs/控件） | `116.0–118.7 FPS`（`max 29.5 ms`） | `59–60 FPS`（`frame 0.77–3.40 ms`，`GPU 2–7%`） | 待复验 |
| 主题切换全屏光带扫屏 | `109.9 FPS`（`max 59.2 ms`） | 首轮暴露 `ScreenTransition` 黑屏（已重构为 `shader_transition`） | 待复验 |
| 波浪全屏转场（Deploy / Pay now） | 无单独脚本数据 | 首轮 `6–33 FPS`（已做 10× 采样优化） | 待复验 |

---

## 4. 多代理协作复盘与 Skill 优化建议

本次采用“主代理验收编排 + Swarm 多代理隔离工作区（`workspace: "share"`）并行”模式，沉淀了以下高价值工程改进点，建议同步反哺到仓库与全局 Skill：

### 4.1 `subagent-prompting` 优化建议

1. **强制结构化回执段 `Decisions & Friction`**：本轮只有阻塞或架构师代理主动披露了坑点，顺利完工的组件代理只回报了 commit 与 API。建议在 Prompt 模板末尾强制要求每个子代理汇报：① 绕过的框架/工具链摩擦；② 非显而易见的权衡决策；③ 值得沉淀到文档或规则的条款。
2. **复用 `waiting` 代理保住 Prompt Cache**：本轮首轮 QA 结束后过早 `kill` 了 `qa-macos`，导致第二轮复验无法复用其上下文和脚本记忆。应明确约定：**`waiting` 状态零额度消耗**，所有负责迭代验证或同域修复的代理保持 `waiting` 复用，直到 PR 最终合并再统一销毁。
3. **强制声明仓库命令网关**：在派发任务约束中显式绑定项目的统一命令入口（如 `mise run fmt` / `mise run check` / `mise run test`），禁止子代理绕过网关直接调用 `hk` 等底层工具。

### 4.2 `dev-workflow` 优化建议

1. **多 worktree 并行热修规程**：明确当某子代理在集成测试中暴露共享层（如 `client/shared`）缺陷时，由主代理在主干分支做小粒度热修提交，各 `share` worktree 通过 `git rebase` 吸收修复后再走完整 pre-commit 提交，严禁使用 `--no-verify`。
2. **可视化验收证据规范**：针对客户端 UI 与动效 PR，明确要求用脚本把多帧动效与组件网格拼接为带时间戳/状态标签的序列长图（Contact Sheet / Filmstrip）和原版对比图，既大幅节省 Agent 检视 Token，也提升 PR 人工验收效率。

### 4.3 `nsh` 与 `nsh-design-guides` 优化建议

1. **补充 NSH 0.9.0 WGSL 跨平台实战红线**：将本文第 2 节验证的 7 条红线（负内边距替代 `Fill` 的 `max_sample_offset`、`shader_transition()` 替代 macOS `ScreenTransition`、无 mipmap 替代方案、Naga `fwidth` 与 `LiveNode` 约束、静止首帧快照对齐）纳入 NSH 技能参考。
2. **补充 `nsh test --target macos` 自动化测试注意事项**：记录 `--fps` HUD 会覆盖右上角（`x: 1165..1435, y: 4..170`）并拦截点击、`app.workCounts()` 仅限无头模式、`waitForGone` 在 JS 端应写作 `waitFor(sel, { state: "gone" })` 等差异，避免测试脚本踩坑。

---

## 5. 1:1 复刻完成后的 UX 进阶优化建议（供决策）

按既定策略，本 PR 严格以 1:1 复刻原版 `/docs` 为验收目标；合并后若继续演进为 Taitide 正式产品级设计系统，结合 `ui-ux-guide` 建议按优先级评估以下四项增强：

1. **离屏循环动画自动休眠（守住 0% 空闲 CPU）**：目前离屏的 `GlassBadge` 与 `GlassCard` 跑马灯让顶部静止态保持 59 FPS（~8% CPU），后续可基于滚动视口可见性暂停离屏 `Animation::looped`，让静止态真正降到 0 FPS / <1% CPU。
2. **桌面端原生菜单栏与快捷键闭环**：为 macOS/Windows 补全 `set_application_menu` 与 `⌘K` 全局命令面板唤醒，让侧边栏与组件文档支持键盘直达与搜索跳转。
3. **触控热区与减弱动态效果精细化**：为移动端（iOS/Android）补足所有小图标按钮的 44pt/48dp `hit_slop` 扩展与底部 Sheet 适配。
4. **向 `longbridge/nsh` 上游提交 `ScreenTransition` 修复 PR**：将本次定位的 `nsh-platform-macos-0.9.0/src/shader.rs` `sync_size` 缺失整理为最小复现与上游 PR，彻底惠及所有 NSH 桌面应用。
