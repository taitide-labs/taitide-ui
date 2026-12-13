# Web UI 组件库向纯 Rust NSH 迁移指南

本指南总结了 `caoxing9/nsh-shadcn` 将 Web 端 `shadcn/ui`（`new-york-v4`）完整移植到 Native Shell（NSH 0.9.0）的工程实践，为在 `client/shared/ui` 中移植 `bilalgursen/liquid-glass` 等 Web 组件库提供可直接复用的架构模式、API 规范与避坑清单。

---

## 1. 架构定位与三层职责边界

将 Web 组件库移植到 NSH 时，首要原则是**不重复造交互与无障碍轮子**。NSH 应用采用严格的三层职责切分：

```mermaid
flowchart TB
    subgraph L1["ui 视觉与组合层 (client/shared/ui 或 nsh-shadcn)"]
        A1["部件拆解与 #[component] API"]
        A2["语义 Token 与视觉样式"]
        A3["上下文协调 (替代 CSS 选择器)"]
        A4["入场/退场与微交互动效"]
    end

    subgraph L2["nsh-base 行为原语层"]
        B1["焦点管理与键盘导航"]
        B2["弹窗定位 / 翻转 / 遮罩关闭"]
        B3["无障碍角色与状态投影"]
        B4["跨端形态适配 (桌面弹窗 / 移动端 Sheet)"]
    end

    subgraph L3["nsh-core 引擎与宿主层"]
        C1["宿主元素 (view / text / scroll / svg / canvas)"]
        C2["响应式运行时 (Signal / Memo / Effect)"]
        C3["Tailwind 4 原生解析器与布局引擎"]
        C4["平台原生视图映射 (macOS / iOS / Web / ...)"]
    end

    L1 -->|"调用行为组件与 *_class / *_style"| L2
    L2 -->|"构建宿主节点树与原生状态"| L3
```

### 1.1 `nsh-base` 无样式陷阱与必配部件清单

`nsh-base` 只负责行为（焦点、键盘、弹窗定位、屏幕阅读器语义），**所有组件与内部子部件在未配置样式前均不可见**。在仅调用根元素 `.bg(...)` 或 `.app_class(...)` 时，样式不会穿透到内部部件，必须显式传入对应的 `*_class` 或 `*_style` 属性。

下表列出高频 `nsh-base` 控件容易遗漏视觉配置的子部件（以 `nsh-shadcn` 为例）：

| `nsh-base` 原语 | 必配视觉属性 | 漏配后果与内部结构注意点 |
|---|---|---|
| `nsh_base::switch()` | `app_class` + `track_class` + `thumb_class` | 漏配 `track_class`（需 `flex flex-1 items-center self-stretch`）会导致滑块无法正确撑开与对齐；漏配 `thumb_class` 则完全看不到开关圆点 |
| `nsh_base::slider()` | `app_class` + `track_class` + `indicator_class` + `range_class` + `thumb_class` | 注意名称映射：`track` 是外层按压热区，`indicator` 才是滑轨（Rail）；若按 Web 习惯给 `indicator` 加 `overflow-hidden` 会裁切内部的 `thumb` |
| `nsh_base::checkbox()` | `app_class` + `indicator_class` + `indicator(...)` | 勾选框与内部对勾图标分离，漏配 `indicator` 时点击无勾选反馈 |
| `nsh_base::progress()` | `app_class` + `track_class` + `indicator_class` | `nsh_base` 直接按百分比设置指示条宽度，不可保留 Web 端的 `w-full flex-1`（会覆盖宽度计算），但需给 `track_class` 设 `h-full w-full` |
| `nsh_base::select()` | `popup_class` + `list_class` + `item_class` + `group_class` + `render_item` + `trigger` | 弹窗默认透明无背景、无边框、无阴影；漏配 `trigger` 则无可点击入口 |
| `nsh_base::menu()` / `submenu()` | `popup_class` + `items` 包装视图 + `trigger` | 不要把 `p-1` 放到 `popup_class` 上，`nsh-base` 会在弹窗内部套一层滚动容器，从而裁切 `MenuSeparator` 的 `-mx-1`；应将 `p-1` 放在外层包裹 `items` 的 `view` 上 |
| `nsh_base::dialog()` / `sheet()` | `OVERLAY` 遮罩样式 + `popup_class` / `backdrop_class` | 模态层默认不绘制半透明背景和卡片容器，需显式绘制遮罩与内容框 |
| `nsh_base::avatar()` | `app_class` + `image_class` + `fallback_class` + `fallback` | 图片加载失败或未就绪时依赖 `fallback` 文本占位 |
| `nsh_base::toast()` | `app_class` + `starting_class` + `ending_class` + `swiping_class` | 必须显式配置入场/退场位态与侧滑时的 `transition-none` |

---

## 2. API 设计与组合范式

### 2.1 `#[component]`、构造函数与快捷方法

对外暴露给业务或 TSX 复用的公开组件遵循统一模板，以 `src/ui/button.rs` 与 `src/lib.rs` 为典型代表：

1. **核心组件定义**：每个可样式化部件对应一个 `#[component]` 函数（如 `pub fn Button(props: ButtonProps, cx: Scope<ButtonEvent>) -> impl IntoElement`）。`#[component]` 宏会自动生成 `ButtonProps` 的链式 setter 与具名元素类型 `ButtonElement`。
2. **必填内容构造函数**：在模块根与 `lib.rs` 中提供小写构造函数，直接接收该组件的核心内容参数，减少调用样板代码：
   - 带必填文本或值：`button("Save")`、`badge("New")`、`card_title("Login")`、`progress(50.0)`
   - 仅作容器的复合部件：`card()`、`card_header()`、`dialog()`、`field()`
   - 语义专用快捷构造：`icon_button(IconName::Plus, "Add")`（自动补齐 `accessibility_label` 与 `ButtonSize::Icon`）
3. **枚举快捷方法**：通过 `impl *Element` 为高频枚举变体提供无参方法（如 `.outline()`、`.destructive()`、`.sm()`），同时保留 `.variant(...)` 与 `.size(...)` 完整接口。
4. **TSX 双端注册**：在模块内实现 `register(registry: &mut Registry)`，并在 crate 根通过 `#[native_module("...")]` 统一导出，使同一套 Rust 实现同时服务 Rust 应用与 TSX 应用。

### 2.2 Props 契约、惰性求值与 `#[non_exhaustive]`

- **Props 类型**：公开组件 Props 统一使用 `Prop<T>`（由 `#[component]` 宏自动接管 `impl IntoReactive<T>` 转换）。内部纯 Rust 辅助函数若不走 `#[component]`，其参数应声明为 `impl IntoReactive<SharedString>`（或对应类型），避免接收 `String` 导致标签值在首帧冻结。
- **默认值与延迟构建**：
  - 所有带合理默认值的字段标注 `#[prop(default)]` 或 `#[prop(default = ...)]`。
  - 浮层类容器（`DialogProps`、`PopoverProps`、`SheetContentProps`、`DropdownMenuProps`）的 `children: Prop<Children>` 必须标注 `#[prop(lazy)]`，确保浮层内容在每次打开时按需实例化，而非组件挂载时即构建全量 DOM。
- **公共枚举演进**：所有公开枚举（`ButtonVariant`、`SheetSide`、`IconName` 等）及对外数据结构必须标注 `#[non_exhaustive]`，并派生 `PropEnum`（配合 `#[prop(rename = "...")]` 与 Web 端 kebab-case 字符串对齐）。
- **插槽替代 `asChild`**：Web 端 Radix / shadcn 的 `asChild` 模式在 Rust 中统一转化为 `Prop<Option<Slot>>`（如 `trigger: Prop<Option<Slot>>`、`leading: Prop<Option<Slot>>`），在组件内部调用 `slot.place(|el| ...)` 注入无障碍属性与事件监听。

### 2.3 受控与非受控状态管理

Web 表单与浮层组件普遍支持受控（`value` / `checked` / `open`）与非受控（`default_*`）双模式。`nsh-shadcn` 抽离了两个高复用状态原语：

1. **`Controllable<T>`**（`src/ui/forms/state.rs`）：内部持有 `controlled: Prop<Option<T>>` 与 `own: Signal<T>`。
   - 读取时走 `self.controlled.get().unwrap_or_else(|| self.own.get())`。
   - 更新时先用 `self.controlled.get_untracked().is_none()` 判断是否处于非受控模式：仅在非受控时写入 `self.own`，而事件（如 `CheckedChange`、`ValueChange`）在两种模式下均向外派发。
   - 初始化 `Signal` 默认值时必须使用 `props.default_checked.get_untracked()`，避免在组件体建立意外订阅。
2. **`OpenContext`**（`src/ui/overlays/open.rs`）：在 `Controllable` 模式基础上增加 `title: Signal<Option<SharedString>>` 与 `description: Signal<Option<SharedString>>`。子部件 `DialogTitle` / `DialogDescription` 挂载时通过 `effect` + `cleanup` 自动注册和注销模态框的无障碍标题与描述，保证屏幕阅读器读出正确上下文。

### 2.4 `.app_class(..)` 与 Typed Styles 选型决策

在 NSH 中，`.app_class` 与类型化样式方法（`.bg(...)`、`.rounded(...)`、`StyleRefinement`、`.style_with(...)`）并非互斥，应按以下边界选型：

| 维度 | `.app_class(..)` + `cn([...])` | Typed Styles（`.bg()` / `.style_with()` / `StyleRefinement`） |
|---|---|---|
| 适用场景 | 1:1 复刻 Web Tailwind 类串；向调用方暴露标准样式覆盖入口；需要触发 `nsh-base` 内部仅通过类名可达的状态（如 `item_class("focus:bg-accent group-selected:opacity-100")`） | 运行时动态计算的视觉效果（如毛玻璃材质、Oklab 色彩混合、Shader 参数）；无需对外暴露 Tailwind 兼容层纯 Rust 私有组件 |
| 覆盖机制 | NSH 原生解析器遵循“同一属性后者胜出”，因此无需 `tailwind-merge`，`cn([...])` 按序拼接并把用户 `class` 放最后即可 | 链式方法按调用顺序合并，`style_with(move \|s\| ...)` 适合多属性随信号联动 |
| 风险与校验 | 未知类名会在运行时被静默丢弃并只输出一条日志，必须为每个组件编写 `cn::unknown_classes(&classes)` 单元测试做编译期门禁 | 编译期强类型检查，不会出现拼写错误静默失效 |

> [!IMPORTANT]
> **移植 `liquid-glass` 的关键启示**：静态结构与交互状态变体适合沿用语义 Token 类名或封装基础样式；涉及实时混合色、高斯模糊、半透明边缘高光与流体参数时，应直接使用 Typed Styles / `StyleRefinement` / 平台 Shader，不要强行用任意值 Tailwind 类名硬凑。

### 2.5 替代 CSS 后代与兄弟选择器

NSH 原生引擎不支持 `:has()`、`[&_svg]:*`、`*:data-[slot=...]`、`peer-*`、`before:` / `after:` 伪元素，这导致 Web 组件库中大量依赖 DOM 结构的联动样式无法直接生效。`nsh-shadcn` 总结了四类标准替代模式：

1. **Prop 显式化（替换 `[&>svg]:*` 与 `has-[>svg]:*`）**：将图标作为具名 `icon: Prop<Option<IconName>>` 传入（如 `Button`、`Alert`、`Badge`），由父组件直接给 `icon(name)` 施加尺寸与颜色，并据此切换内边距或 Grid 列数（`Alert` 有图标时切为 `grid-cols-[1rem_1fr]`）。
2. **显式子节点替换伪元素（替换 `before:` / `after:`）**：例如 `TabsTrigger` 的下划线在 Web 端用 `after:` 绘制，在 NSH 中改为显式子视图 `view().pointer_events(PointerEvents::None).app_class(underline_classes)`，并通过 `group` + `group-selected:opacity-100` 控制显隐；`TooltipContent` 的箭头改为旋转 45 度的绝对定位子视图。
3. **Context + `Counter` 协同（替换 `has-*` 与 `peer-*`）**：
   - `Field` 提供 `FieldContext`，`FieldContent` 挂载时置位 `has_content`，`Checkbox` / `RadioGroupItem` 读取该上下文并自动附加 `mt-px`；`FieldLabel` 通过 `ChoiceCard` 上下文感知内部 `Field` 及其控件的 `checked` 状态，实现整卡选中高亮与点击激活控件。
   - `Message`（`src/ui/chat/message.rs`）针对“内部是否存在任意一个 `MessageFooter` 或幽灵 `Bubble`”的场景，使用 `Counter(Signal<u32>)` 与 `count_while`（内部结合 `effect` 和 `cleanup` 增减计数），将结果通过 `.project_data("has-footer", ...)` 投影为 `group-data-has-footer/message:`。
4. **Trait 反射子项属性（替换 `[&>*:not(:first-child)]`）**：`ButtonGroup`（`src/ui/forms/button_group.rs`）定义 `ButtonGroupItem` trait，在 `.item(child)` 中通过 `self.__element().__props_mut()` 读取子项自身属性（如判断是否为 `ButtonVariant::Outline` 或 `InputElement`），动态拼装 `rounded-l-none border-l-0 ... first:rounded-l-md last:rounded-r-md` 与 `flex-1`。

---

## 3. 主题 Token、动态色彩与深浅模式

### 3.1 语义 Token 与自定义 `cssVars`

严禁在组件表现层硬编码十六进制色值或原始 `rgba()`。

- **标准语义 Token**：直接消费 `nsh_base::theme()`（返回 `Arc<Theme>`），所有颜色字段均为自带明暗双值的 `AdaptiveColor`（`background`、`foreground`、`card`、`popover`、`primary`、`secondary`、`muted`、`accent`、`destructive`、`border`、`input`、`ring`、`chart_1..5`、`sidebar_*` 等）。
- **扩展自定义 Token**（适合 `liquid-glass` 的玻璃底色、高光描边、模糊叠加层等专属色板）：在应用 `nsh.json` 的主题文件中通过 `cssVars` 声明 `light` / `dark` 双模式变量，在 Rust 侧通过 `theme().color("token-name").unwrap_or(theme().fallback)` 与 `theme().number("radius-glass").unwrap_or(...)` 读取。由于查找返回 `Option`，必须提供显式回退并封装到统一的 `ui/theme` 模块中，禁止 `.unwrap()`。

### 3.2 `AdaptiveColor` 闭包陷阱与底层 `Hsla` 接口

- **保持主题热切换**：`.bg(theme().primary)` 会在构建时锁定当前 `Arc<Theme>` 快照（仅能随系统切换亮暗，无法响应运行时换肤）；必须写成 `.bg(move || theme().primary)`。
- **需要解析 `Hsla` 的属性**：`input()` 的 `placeholder_color`、`caret_color`、`selection_color` 等底层 setter 接收解析后的 `Hsla` 而非 `AdaptiveColor`，需在响应式闭包中调用 `color(theme().muted_foreground)` 进行实时解析。

### 3.3 动态衍生色与色彩空间差异

Web 组件库常使用 CSS `oklch(from var(--primary) ...)` 或 `color-mix(in oklch, ...)` 计算悬停与浅底色（如 `BubbleVariant::Tinted` 与 `Secondary`）。`src/ui/chat/bubble.rs` 给出了在 Rust 中 1:1 复现的示范：

- 将 `theme.primary` 的 `.light` 与 `.dark` 分量分别转换到 Oklab 空间调整亮度与色度，或使用 `Hsla::mix_oklab` 进行混合，再重新组装为 `AdaptiveColor::new(light_hsla, dark_hsla)`，通过 `.style_with` 应用。
- **跨渲染器色域残留差异**：浏览器（Chrome）会在 Display P3 色域绘制部分超 sRGB 的 OKLCH 颜色（尤其是浅色模式的 `destructive`），而 NSH 会将其裁剪至 sRGB，视觉对比出现轻微饱和度差异属平台色域边界特性。

---

## 4. 状态样式、布局差异与动效体系

### 4.1 原生状态映射与优先级差异

NSH 的交互状态变体（`hover:`、`active:`、`focus:`、`focus-visible:`、`disabled:`、`selected:`、`checked:`、`dark:`、`group-*`）由平台引擎直接切换，**无需通过 `Signal` 手动维护 hover/pressed 状态**。移植 Radix/Base UI 状态时按以下规则映射：

| Web / Radix 状态写法 | NSH 对应写法 | 说明与注意点 |
|---|---|---|
| `data-[state=open]:*` | `aria-expanded:*` 或 `.project_data(...)` | `nsh-base` 触发器向内投影 `aria-expanded`；自定义容器可用 `.project_data("open", ...)` + `data-open:*` |
| `data-[state=checked\|on]:*` | `checked:*` / `aria-pressed:*` | 注意：NSH 中 `checked:` 优先级**低于**交互态（`focus-visible:`），`Checkbox` 需补 `focus-visible:checked:border-primary` |
| `data-[state=active]:*` | `selected:*` | 用于 `TabsTrigger`、`Calendar` 日期格、`Select` 选项（`group-selected:`） |
| `data-[highlighted]:*` | `focus:*` | `nsh-base` 的菜单与选择列表将指针悬停/键盘高亮均映射为焦点态 |
| `data-[disabled]:*` | `disabled:*` | `Slider` 不可在 `thumb` 上再写 `disabled:opacity-50`，否则会在根元素降透明度基础上二次变暗 |
| `aria-invalid:*` | `invalid: Prop<bool>` 或 `AccessibilityState::invalid` | 文本输入框 `input()` 支持 `aria-invalid:` 状态投影；普通 `view()`（如 `Badge`、`Select`）需用 `invalid` 属性切换边框类 |

### 4.2 排版与 Flexbox 行为差异（必改项）

1. **默认字号差异**：浏览器 `body` 默认 `16px / 1.5`，Web 组件常省略根节点字号直接继承；NSH 默认文本为 `14pt`。因此 `Card` 及所有脱离父级继承树的 Portal 内容（`DialogContent`、`PopoverContent`、`SheetContent`、`DrawerContent`）必须显式补 `text-base`。
2. **Flex 收缩差异**：CSS Flex 子项默认 `flex-shrink: 1`，而 NSH（类似 Yoga）默认 `flex-shrink: 0`。所有单行截断文本或需要被邻近按钮挤压的输入框（`Input`、`Textarea`）必须显式加上 `shrink` 与 `min-w-0`。
3. **`flex-1` 与 `flex-auto`**：在 `w-fit` 容器（如 `TabsList`）中，`flex-1`（`0%` 基础宽度）在 NSH 下会导致无法撑开父容器或强行均分宽度，应替换为 `flex-auto`。
4. **纵向幻灯片高度**：垂直排列的 `CarouselItem` 需补 `min-h-auto`，防止被 `basis-full` 压缩至零高度。
5. **断点排序差异**：Tailwind 4 在 CSS 中将 `group-data-*` 排在响应式断点之后，而 NSH 将 `sm:` / `md:` 断点排在状态变体之后。若状态变体本意要覆盖断点样式（如 `DrawerHeader` 在上下方向居中覆盖 `md:text-left`），需在条件分支中直接剔除冲突断点。
6. **无 `calc()` 与视口单位**：`h-[calc(100%-1px)]`、`max-h-[80vh]` 等写法 NSH 无法解析，需换算为固定点值（如 `h-[29px]`）或容器百分比（`max-h-[80%]`）；全局自定义高优先级覆盖（如在外部容器中重置 `SidebarProvider` 的 `min-h-svh`）需使用 `!` 前缀（`.app_class("!min-h-0 h-full")`）。

### 4.3 动效体系与减弱动画

Web 端常用的 `tw-animate-css` 关键帧（`animate-in fade-in-0 zoom-in-95`）与多属性过渡列表（`transition-[color,box-shadow]`）在 NSH 中不可用，按组件家族映射如下：

- **通用过渡**：`transition-[color,box-shadow]` 替换为 `transition`（NSH 的 `transition` 默认覆盖颜色、透明度、阴影与变换，恰好包含 Focus Ring）。
- **锚定浮层（`Popover` / `Tooltip` / `DropdownMenu`）**：通过 `src/ui/overlays/motion.rs` 统一配置 `popup_class`（150ms cubic-bezier 与朝向触发器的 `origin-*`）、`popup_starting_class`（`opacity-0 scale-95` 叠加沿触发方向 8pt 位移）与 `popup_ending_class`（`opacity-0 scale-95`）。
- **模态框 / 抽屉 / 折叠面板 / Toast**：
  - `Dialog` / `AlertDialog`：使用 `nsh_base::dialog().animation(ModalAnimation::Fade)` 整层淡入淡出。
  - `Sheet` / `Drawer`：交由 `nsh_base::sheet()` 原生滑入与 `close_on_swipe` 手势物理驱动。
  - `Accordion`：调用 `nsh_base::accordion_panel().reveal(true)` 启用原生弹性高度展开，配合 `group-aria-expanded:rotate-180` 驱动箭头旋转。
  - `Sonner`：使用 `nsh_base::ToastManager::new(ToastMotion::sonner())` 与 `ToastStackState` 处理堆叠缩放与滑动消除，单条卡片仅保留 `starting_class` / `ending_class`（400ms 位移淡入淡出）并在拖拽时附加 `swiping_class("transition-none")`。
- **高频连续动效与无障碍降级**（针对 `liquid-glass`）：对于持续交互或跟随拖拽的物理动画（如流体阻尼、光晕跟随、数值插值），应使用 `AnimatedValue`（`animated_value`、`.bind_opacity`、`.bind_translate_y`），**禁止每帧写 `Signal` 触发重绑定**；同时在自定义弹簧或显式动画中尊重系统减弱动画设置（Reduced Motion），将位移动效降级为纯透明度过渡或即时切换。

---

## 5. 图标与 SVG 资源抽象

`src/icon.rs` 展示了轻量化、无外部运行时网络依赖的矢量图标体系：

1. **枚举与内联路径宏**：使用 `icons! { ArrowDown => "arrow-down", r#"..."#; ... }` 宏生成 `#[non_exhaustive]` 枚举 `IconName`，派生 `PropEnum` 并保留 `#[prop(rename = "kebab-case")]` 供 TSX 传字符串使用。
2. **颜色继承**：SVG 模板统一设置 `stroke="currentColor"`，NSH 的 `svg` 元素会自动将其解析为当前上下文文本颜色（如 `text-muted-foreground` 或 `text-destructive`）。若需实心图标（如 `RadioGroupItem` 或菜单单选圆点），将 `fill="none"` 替换为 `fill="currentColor"`。
3. **尺寸与无障碍分流**：
   - `icon(name)`：装饰性图标默认 `16pt`（`.size(px(16.0))`）、`.flex_shrink_0()` 与 `.accessibility_elements_hidden(true)`，避免读屏器重复播报旁边已有文字的控件。
   - `labeled_icon(name, label)`：独立语义图标显式开启 `.accessible(true)`、`.role(AccessibilityRole::Image)` 与 `.label(...)`。

---

## 6. 视觉验证与自动化测试流水线

为确保移植后的原生组件在结构、交互与像素表现上与源 Web 组件库保持一致，推荐复用 `nsh-shadcn` 的三层验证闭环：

```mermaid
flowchart LR
    S1["1. 静态类表门禁<br/>(cargo test --lib)"] --> S2["2. 端到端交互与真实截图<br/>(nsh test --target macos)"]
    S2 --> S3["3. 浏览器基准页渲染<br/>(tools/reference.py)"]
    S3 --> S4["4. 明暗双模式像素 Diff<br/>(reference/compare.html)"]
    S4 -->|"发现偏差"| S1
```

### 6.1 静态类名完整性门禁（`cargo test --lib`）

由于未知 Tailwind 类名在运行时只记录日志并静默丢弃，每个组件模块末尾都包含 `every_class_is_known_to_nsh` 单元测试：遍历该组件**所有 `Variant × Size × State` 组合**生成的类名，调用 `crate::cn::unknown_classes(&classes)`（基于 `nsh_core::tailwind::Theme` 与 `nsh_base::tokens_of(None)` 解析）断言未知类列表为空。这是防止类名拼写错误或引入 NSH 不支持语法的第一道防线。

### 6.2 无头测试（`nsh_testing::Headless`）与平台真实窗口测试

- **`nsh_testing::Headless`（Rust 单元测试）**：以 60 Hz 虚拟时钟在内存中运行完整引擎，适合高速回归复杂状态机、异步任务、`work_counts()` 性能回归及无障碍属性树断言；但 **Headless 不执行真实光栅化绘制，无法发现空 `track_style` 导致的“功能通过但画面全白”问题**。
- **`nsh/test` 真实窗口测试与截图（`examples/gallery/tests/*.test.tsx`）**：通过 `nsh test --target macos` 启动真实平台窗口（固定 `880×640`、传入 `storage: { page, bare: "1" }` 与 `colorScheme: "light" | "dark"`），执行 `app.press`、`app.type`、`app.hover`、`app.drag` 与 `app.accessibility` 断言。对于交互触发型组件（`Dialog`、`Popover`、`Select`、`Tooltip`），测试脚本先模拟触发动作并用 `app.waitFor(...)` 等待入场动画稳定（如等待 `700ms`，并将鼠标移至无关区域消除残留 hover 态）后再截取 `screenshots/<id>-{light,dark}.png`。

### 6.3 HTML 基准对比与文档预览生成

1. **`tools/reference.py`**：读取 `tools/reference/<id>.html`（包含与 Gallery 完全一致的文案、状态属性与已手工合并的 Tailwind 类），使用与 NSH 相同的 OKLCH Neutral Token 变量与内联 `src/icon.rs` SVG 字形，借助 `@tailwindcss/browser@4` 生成 `reference/<id>.html` 并导出 880×640 @2x 基准图。
2. **`reference/compare.html?c=<id>`**：利用 CSS `mix-blend-mode: difference` 将 Web 基准图与 NSH macOS 真实截图叠加对比（纯黑即像素完全一致），同时在明暗两种主题下排查边框对比度、行高、圆角、阴影与裁剪残留。
3. **`tools/thumbs.py` & `tools/preview.py`**：从截图自动裁切去标题栏并居中生成 800×500 WebP 缩略图，同时通过 `nsh package --target web` 将 Gallery 打包为交互式组件文档站。

---

## 7. 高频陷阱与反模式排查清单

在代码审查与合入 `client/shared/ui` 前，逐项核对以下反模式：

| 反模式 | 典型表现 / 成因 | 正确做法 |
|---|---|---|
| **组件体快照读取** | 在 `#[component]` 主体内直接写 `let v = props.label.get()` 或 `theme().primary` 并传给子元素，导致后续状态变化或换肤不更新 | 仅将 `get_untracked()` 用于初始化 `Signal` 默认值或一次性分支；所有动态绑定一律传入闭包 `move \|\| props.label.get()` |
| **Trigger Slot 嵌套 `Button`** | 将 `Button` 放入 `Dialog` / `Popover` / `DropdownMenu` 的 `trigger` 插槽。`nsh-base` 会在插槽外层包裹可交互节点以注入按压与 `aria-expanded`，内嵌 `Button` 会拦截点击事件导致浮层无法打开 | 为 Trigger 编写独立的轻量包装组件（参考 `DropdownMenuTrigger`），用普通 `view()` 应用 `button_classes(...)`，把按压与焦点权留给 `nsh-base` 包装层 |
| **`translate` 居中导致点击失效** | 直接移植 `fixed top-[50%] left-[50%] translate-x-[-50%] translate-y-[-50%]` 居中弹窗。NSH 的 `translate` 只偏移绘制图元而不移动布局命中盒，导致超半屏弹窗下半部分可见却点不到 | 改用全屏弹性居中容器（`fixed inset-0 flex items-center justify-center p-4`）并设置 `.pointer_events(PointerEvents::BoxNone)` |
| **外向 Focus Ring / 滑块 / 分割线被裁切** | 祖先容器设置了 `overflow-hidden` 裁掉 `focus-visible:ring-[3px]`；或照搬 `Slider` 滑轨的 `overflow-hidden` 裁掉滑块；或在 `Menu` 的 `popup_class` 设 `p-1` 裁掉分割线 `-mx-1` | 保持焦点控件外围留白，仅在真正滚动区域裁剪；`Slider` 滑轨去 `overflow-hidden` 改用 `range` 自身 `rounded-full`；`Menu` 内边距下移到包裹 `items` 的 `view` |
| **主菜单 `popup_class` 宽度污染子菜单** | 将 `w-56` 直接写入 `DropdownMenu` 的 `popup_class`，而 `nsh-base` 会让子菜单继承父菜单的弹窗样式，导致二级菜单被迫同宽 | `popup_class` 只保留通用边框、圆角、背景与阴影，将 `content_class`（如 `w-56`）应用到内层的 `items_view` |
| **忽略 `nsh-base` 隐藏结构差异** | 照搬 Web 端 `Progress` 指示条的 `w-full flex-1` 导致宽度覆盖百分比；或在 `Calendar` 周行写 `flex` 导致强行显示本应隐藏的第六周 | 仔细核对 `nsh-base` 对应元件文档与源码，确认哪些类由引擎内部控制（如 `display`、进度宽度）并从样式串中剔除 |
| **阻塞式动画与跨家族硬耦合** | 用 `Signal` 在计时器里逐帧插值驱动动效；或在 `basics` / `forms` 内部直接跨家族依赖组件导致包结构紧耦合 | 高频动画使用 `AnimatedValue` 并响应减弱动画偏好；跨家族组合元素（如 `FieldLabel` 复用 `Label` 样式、`Combobox` 复用 `InputGroup` 样式）时优先共享样式常量或提取公共内部基础模块 |
