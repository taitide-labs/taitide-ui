# Taitide UI 设计系统与动效清单

本文档定义 `client/shared/src/ui` 原生 Liquid Glass 组件库及 `/docs` 1:1 复刻页的视觉令牌、平台边界与动效清单，在界面代码实现前先确立基准。

## 目标平台与形态策略

- **桌面与 Web**：作为默认验收基准（1440×900），支持完整悬停、指针拉拽、键鼠焦点环、顶部导航胶囊与三栏文档外壳。
- **移动端（iOS / Android）**：保持最小 44pt / 48dp 触控热区，支持安全区域内边距与窄屏单列自适应，不依赖悬停态暴露核心操作。
- **TUI / 无 GPU 环境**：当 `shaders_available()` 为 `false` 时自动回退到基于语义令牌的半透明表面与清晰边框，保证可读性与交互完整性。

## 语义色彩与表面令牌

应用界面统一通过 `client/app/theme.json` 与 `client/shared/src/tokens.rs` 消费语义令牌，禁止在页面和控件中散落原始色值：

- 主表面：`background`（`#fbfbfc` / `#08090a`）、`surface`（`#ffffff` / `#0d0e10`）、`stage`（`#ececee` / `#121315`）、`muted`（`#f3f3f5` / `#131416`）。
- 文本层级：`foreground`、`muted-foreground`、`faint`，均满足 4.5:1 对比度。
- 边框与框架：`border`、`border-strong`、`rail`、`node`、`ring`、`brand`。
- 状态色：`kind-new`、`kind-improved`、`kind-fixed`、`kind-removed`。

## 动效清单（Motion Inventory）

所有动态效果均在原生 UI/GPU 线程以 `AnimatedValue`、`Spring` 与 WGSL 着色器驱动，静止态不读取 `nsh.time`（零空闲开销）。

| 交互或状态变化 | 工具与参数 | 减弱动态效果（Reduced Motion） |
| --- | --- | --- |
| 玻璃按钮悬停与按压膨胀 | `AnimatedValue` + `HOVER_X`（`omega=17, zeta=0.42`）/ `HOVER_Y`（`omega=12, zeta=0.34`）/ `PRESS`（`omega=16, zeta=0.60`） | 直接切换静态缩放，取消弹性形变 |
| 按钮按压高光与指针光斑 | `Animation::sequence` 驱动 `GLOW_RISE`（`omega=60`）/ `GLOW_FADE`（`omega=5.5`）与 `LIGHT_RISE` / `LIGHT_FADE` | 缩短为静态微弱反馈，无脉冲扩散 |
| 玻璃按钮橡胶拉拽回弹 | `pan_values` 绑定 + 释放触发 `PULL_RELEASE`（`omega=12.57, zeta=0.58`） | 禁用位移拉拽，保持原位 |
| 动作按钮水滴融合与完成脉冲 | `DROPLET_OUT`（`omega=5, zeta=0.72`）/ `DROPLET_IN`（`omega=13, zeta=0.70`）+ 融合后 `GLOW` 脉冲 | 直接切换为已合并状态与结果文案 |
| 标签页折射透镜滑动 | `SLIDE`（`omega=14, zeta=0.75`）驱动 `cx`/`hx` + 数字滚轮弹簧 | 透镜与数字瞬时切至目标项 |
| 滑块 / 开关 / 复选框按压形变 | `control_lens.wgsl` 单个 `press` 弹簧（`PRESS`）+ 拖拽 `DRAG`（`omega=40, zeta=0.999`） | 跳过透镜放大，直接更新数值与开关态 |
| 下拉选择 / 菜单 / 浮层粘连展开 | `liquid_glass.wgsl` `blob_*` + `GOOEY_OPEN`（`omega=11`）/ `GOOEY_CLOSE`（`omega=26`）或 `MORPH_OPEN` | 仅做瞬时显隐切换 |
| 搜索栏与输入框液滴萌芽 / 校验抖动 | `BUD_OUT`（`omega=10.8`）/ `BUD_IN`（`omega=31.46`）与输入错误横向弹簧抖动 | 取消萌芽与抖动，直接显示清除按钮与错误胶囊 |
| 对话框 / 手风琴 / 滑动确认 | 对话框淡入上浮、手风琴高度与圆角弹簧展开、滑动确认磁吸与完成光晕 | 瞬时切换展开与确认态 |
| 轻提示抵达与整页向心吸附 | 根 `screen_transition()` 播放 `gather_ripple.wgsl`（`360ms` 聚拢 + 波纹）+ 堆叠展开弹簧 | 禁用整页吸附波纹，提示直接淡入 |
| 滚动徽章与日期滚轮 | 徽章原生 `Animation::timing` 循环平铺；日期滚轮 `decay_within` 惯性减速并磁吸对齐 | 徽章停止滚动；滚轮改为直接步进切换 |
| 顶栏导航胶囊滑块与 Docs 下拉面板 | `AnimatedValue` 220ms 滑动指示胶囊 + `Docs` 面板展开/收起 | 瞬时切换高亮与面板 |
| Copy Page 图标切换与右侧目录指示条 | Copy ↔ Check 图标缩放淡入淡出（150ms）；目录指示条 200ms 跟随滚动 | 瞬时替换图标与目录指示位 |
| 顶栏主题切换全屏光带转场 | 根 `screen_transition()` 播放 `theme_band_sweep.wgsl`（620ms 向心聚拢 + 暗幕 + 余弦色带扫屏） | 禁用扫屏，立即切换亮暗主题 |
| 全局波浪转场（`sweepPage`） | 根 `screen_transition()` 播放 `distortion_wave_sweep.wgsl`（OKLab 折射色散波浪 + 边缘光晕） | 禁用全屏波浪，立即完成状态切换 |
