//! Liquid Glass top-right frosted toast stack (`GlassToaster`) and reactive [`ToastStore`].

use std::rc::Rc;
use std::time::Duration;

use nsh_base::{ToastMotion, ToastTransitionStatus};
use nsh_core::prelude::*;
use nsh_core::time::{Instant, now};

use crate::icons::{IconName, icon};
use crate::kernel::toast::{ToastKernel, ToastSlotStatus, toast_card_is_interactive};
use crate::motion::{PRESS, animate_spring, animate_timing};
use crate::sweep::{SweepController, use_sweep};
use crate::tokens;
use crate::ui::glass_layer::{
    GlassLayerController, GlassMaterial, GlassOptics, GlassUnderlayConfig, glass_underlay,
};

#[cfg(test)]
mod tests;

const DEFAULT_DURATION_MS: u64 = 5000;
const TICK_INTERVAL_MS: u64 = 100;
const DEFAULT_OFFSET_PT: f32 = 16.0;
const DEFAULT_WIDTH_PT: f32 = 360.0;
const DEFAULT_VIEWPORT_W: f32 = 1440.0;
const TOAST_HEIGHT_EST_PT: f32 = 68.0;
const TOAST_GAP_PT: f32 = 10.0;
const COLLAPSED_PEEK_PT: f32 = 12.0;
const COLLAPSED_SCALE_STEP: f32 = 0.05;
const COLLAPSED_VISIBLE: usize = 3;
const HEADER_HEIGHT_PT: f32 = 44.0;
const HEADER_GAP_PT: f32 = 10.0;
const TOAST_RADIUS_PT: f32 = 22.0;
const TOAST_PAD_PT: f32 = 14.0;

const TOAST_OPTICS: GlassOptics = GlassOptics {
    corner_radius: TOAST_RADIUS_PT,
    refract: 10.0,
    frost_blur: 14.0,
    frost_mix: 0.96,
    frost_cover: 0.42,
    mirror_line: 0.16,
    mirror_band: 0.12,
    mirror_reach: 18.0,
    shadow: 0.14,
    shadow_soft: 20.0,
    shadow_offset: 10.0,
    shadow_flush: 1.0,
    ..GlassOptics::CARD
};

/// Unique identifier for a toast inside [`ToastStore`].
pub type ToastId = u64;

/// Semantic tone for a Liquid Glass toast item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum ToastTone {
    /// Neutral frosted glass toast.
    #[default]
    Default,
    /// Success confirmation toast.
    Success,
    /// Error / failure notification toast.
    Error,
    /// Warning notification toast.
    Warning,
    /// Informational notification toast.
    Info,
}

/// Interactive pill action attached to a toast (e.g. `"Undo"`).
#[derive(Clone)]
#[non_exhaustive]
pub struct ToastAction {
    /// Action button label.
    pub label: SharedString,
    /// Callback executed when the action pill is pressed.
    pub on_press: Option<Rc<dyn Fn()>>,
}

impl ToastAction {
    /// Creates a toast action pill labeled `label`.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            on_press: None,
        }
    }

    /// Attaches a press handler to the action pill.
    pub fn on_press(mut self, f: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(f));
        self
    }
}

/// Input payload accepted by [`ToastStore::push`].
#[derive(Clone)]
#[non_exhaustive]
pub struct ToastInput {
    /// Primary toast headline.
    pub title: SharedString,
    /// Optional secondary detail line.
    pub description: Option<SharedString>,
    /// Optional leading icon override.
    pub icon: Option<IconName>,
    /// Semantic tone.
    pub tone: ToastTone,
    /// Optional action pill button (`Undo`, `Open`, `View`).
    pub action: Option<ToastAction>,
    /// Auto-dismiss duration in milliseconds (`5000` by default).
    pub duration_ms: Option<u64>,
}

impl ToastInput {
    /// Creates a toast input with `title` and a 5-second default timeout.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            icon: None,
            tone: ToastTone::Default,
            action: None,
            duration_ms: Some(DEFAULT_DURATION_MS),
        }
    }

    /// Sets the secondary description line.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets an explicit leading stroke icon.
    pub fn icon(mut self, icon_name: IconName) -> Self {
        self.icon = Some(icon_name);
        self
    }

    /// Sets the semantic tone.
    pub fn tone(mut self, tone: ToastTone) -> Self {
        self.tone = tone;
        self
    }

    /// Attaches an inline action button (e.g. `ToastAction::new("Undo")`).
    pub fn action(mut self, action: ToastAction) -> Self {
        self.action = Some(action);
        self
    }

    /// Overrides the auto-dismiss duration in milliseconds (`None` disables auto-dismiss).
    pub fn duration_ms(mut self, duration_ms: Option<u64>) -> Self {
        self.duration_ms = duration_ms;
        self
    }
}

/// Stored toast record managed by [`ToastStore`].
#[derive(Clone)]
pub struct ToastItem {
    /// Unique toast identifier.
    pub id: ToastId,
    /// Primary toast headline.
    pub title: SharedString,
    /// Optional secondary description line.
    pub description: Option<SharedString>,
    /// Optional leading icon.
    pub icon: Option<IconName>,
    /// Semantic tone.
    pub tone: ToastTone,
    /// Optional inline action pill.
    pub action: Option<ToastAction>,
    /// Auto-dismiss timeout in milliseconds.
    pub duration_ms: Option<u64>,
}

fn glass_toast_motion() -> ToastMotion {
    ToastMotion {
        duration: Duration::from_millis(360),
        exit_duration: Duration::from_millis(160),
        collapsed_peek: px(COLLAPSED_PEEK_PT),
        expanded_gap: px(TOAST_GAP_PT),
        collapsed_scale_step: COLLAPSED_SCALE_STEP,
        collapsed_visible: COLLAPSED_VISIBLE,
    }
}

fn slot_to_transition_status(status: ToastSlotStatus) -> ToastTransitionStatus {
    match status {
        ToastSlotStatus::Starting => ToastTransitionStatus::Starting,
        ToastSlotStatus::Present => ToastTransitionStatus::Present,
        ToastSlotStatus::Ending => ToastTransitionStatus::Ending,
    }
}

/// Reactive `Copy` store managing the Liquid Glass toast queue, expansion, and gather ripple.
#[derive(Clone, Copy)]
pub struct ToastStore {
    kernel: Stored<ToastKernel>,
    items: Stored<Vec<ToastItem>>,
    last_advance: Stored<Instant>,
    revision: Signal<u64>,
    expanded: Signal<bool>,
    viewport_width: Signal<f32>,
    sweep: Stored<Option<SweepController>>,
    gather_enabled: Signal<bool>,
}

impl ToastStore {
    /// Creates an empty toast store bound to the current reactive owner.
    pub fn new() -> Self {
        let motion = glass_toast_motion();
        let enter_ms = motion.duration.as_millis() as u64;
        let exit_ms = motion.exit_duration.as_millis() as u64;
        Self {
            kernel: stored(ToastKernel::new(enter_ms, exit_ms, 4)),
            items: stored(Vec::new()),
            last_advance: stored(now()),
            revision: signal(0),
            expanded: signal(false),
            viewport_width: signal(DEFAULT_VIEWPORT_W),
            sweep: stored(use_sweep()),
            gather_enabled: signal(true),
        }
    }

    /// Pushes a new toast onto the stack and fires the top-right page-gather ripple.
    pub fn push(&self, input: ToastInput) -> ToastId {
        let id = self.kernel.with(|k| k.push(input.duration_ms));
        let item = ToastItem {
            id,
            title: input.title,
            description: input.description,
            icon: input.icon,
            tone: input.tone,
            action: input.action,
            duration_ms: input.duration_ms,
        };
        self.items.with(|list| {
            list.push(item);
            let live_ids: Vec<u64> = self
                .kernel
                .with(|k| k.visible_slots(16).into_iter().map(|s| s.id).collect());
            list.retain(|entry| live_ids.contains(&entry.id));
        });
        self.last_advance.replace(now());
        self.revision.update(|r| *r = r.wrapping_add(1));
        if self.gather_enabled.get_untracked()
            && let Some(sweep) = self.sweep.get()
        {
            let window_w = self.viewport_width.get_untracked().max(120.0);
            sweep.trigger_gather_ripple((window_w - 40.0, 40.0));
        }
        id
    }

    /// Shorthand to push a simple titled toast with the 5-second timeout.
    pub fn show(&self, title: impl Into<SharedString>) -> ToastId {
        self.push(ToastInput::new(title))
    }

    /// Dismisses a single toast by `id`.
    pub fn dismiss(&self, id: ToastId) {
        let _ = self.kernel.with(|k| k.dismiss(id));
        let next_expanded = self.kernel.with(|k| k.is_expanded());
        self.expanded.set(next_expanded);
        self.revision.update(|r| *r = r.wrapping_add(1));
    }

    /// Dismisses all toasts in the stack and collapses the list header.
    pub fn dismiss_all(&self) {
        let _ = self.kernel.with(|k| k.dismiss_all());
        self.expanded.set(false);
        self.revision.update(|r| *r = r.wrapping_add(1));
    }

    /// Returns whether the stack is currently expanded into a full list (reactive).
    pub fn is_expanded(&self) -> bool {
        self.expanded.get()
    }

    /// Expands or collapses the toast stack.
    pub fn set_expanded(&self, expanded: bool) {
        self.kernel.with(|k| k.set_expanded(expanded));
        let actual = self.kernel.with(|k| k.is_expanded());
        self.expanded.set(actual);
    }

    /// Toggles the expanded list state when at least two toasts are active.
    pub fn toggle_expanded(&self) {
        self.kernel.with(|k| k.toggle_expanded());
        let actual = self.kernel.with(|k| k.is_expanded());
        self.expanded.set(actual);
    }

    /// Returns the number of active (non-ending) toasts (reactive).
    pub fn count(&self) -> usize {
        let _ = self.revision.get();
        self.active_count_untracked()
    }

    /// Returns the total mounted toast count including exiting toasts (reactive).
    pub fn total_mounted(&self) -> usize {
        let _ = self.revision.get();
        self.kernel.with(|k| k.total_mounted())
    }

    /// Snapshots visible toasts up to `limit`, oldest first (reactive).
    pub fn visible_items(&self, limit: usize) -> Vec<(ToastId, ToastItem, ToastTransitionStatus)> {
        let _ = self.revision.get();
        let slots = self.kernel.with(|k| k.visible_slots(limit));
        self.items.with(|list| {
            slots
                .into_iter()
                .filter_map(|slot| {
                    let item = list.iter().find(|entry| entry.id == slot.id)?.clone();
                    Some((slot.id, item, slot_to_transition_status(slot.status)))
                })
                .collect()
        })
    }

    /// Advances toast lifecycle and auto-dismiss timers (paused while expanded).
    pub fn advance(&self, at: Instant) {
        let prev = self.last_advance.replace(at);
        if self.kernel.with(|k| k.total_mounted() == 0) {
            return;
        }
        let dt_ms = at.saturating_duration_since(prev).as_millis() as u64;
        let changed = self.kernel.with(|k| k.advance(dt_ms));
        if changed {
            let live_ids: Vec<u64> = self
                .kernel
                .with(|k| k.visible_slots(16).into_iter().map(|s| s.id).collect());
            self.items
                .with(|list| list.retain(|entry| live_ids.contains(&entry.id)));
            let next_expanded = self.kernel.with(|k| k.is_expanded());
            self.expanded.set(next_expanded);
            self.revision.update(|r| *r = r.wrapping_add(1));
        }
    }

    /// Records the current viewport width for accurate top-right gather ripple coordinates.
    pub fn set_viewport_width(&self, width: f32) {
        if width > 0.0 {
            self.viewport_width.set(width);
        }
    }

    /// Enables or disables the page-gather ripple when toasts arrive.
    pub fn set_gather(&self, enabled: bool) {
        self.gather_enabled.set(enabled);
    }

    fn bind_sweep(&self, sweep: Option<SweepController>) {
        if sweep.is_some() {
            self.sweep.replace(sweep);
        }
    }

    fn active_count_untracked(&self) -> usize {
        self.kernel.with(|k| k.active_count())
    }

    fn dismiss_newest(&self) {
        if self.kernel.with(|k| k.dismiss_newest()).is_some() {
            let next_expanded = self.kernel.with(|k| k.is_expanded());
            self.expanded.set(next_expanded);
            self.revision.update(|r| *r = r.wrapping_add(1));
        }
    }
}

impl Default for ToastStore {
    fn default() -> Self {
        Self::new()
    }
}

/// Fixed top-right frosted Liquid Glass toast stack (`glass-toast.tsx`).
pub struct GlassToaster {
    store: ToastStore,
    title: SharedString,
    less_label: SharedString,
    clear_label: SharedString,
    gather: bool,
    offset: f32,
    width: f32,
    max_visible: usize,
}

impl GlassToaster {
    /// Creates a top-right toaster bound to `store`.
    pub fn new(store: ToastStore) -> Self {
        Self {
            store,
            title: "Notifications".into(),
            less_label: "Show less".into(),
            clear_label: "Clear".into(),
            gather: true,
            offset: DEFAULT_OFFSET_PT,
            width: DEFAULT_WIDTH_PT,
            max_visible: 4,
        }
    }

    /// Sets the expanded header title (`"Notifications"` by default).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// Sets the collapse button label (`"Show less"` by default).
    pub fn less_label(mut self, label: impl Into<SharedString>) -> Self {
        self.less_label = label.into();
        self
    }

    /// Sets the clear-all button accessibility label (`"Clear"` by default).
    pub fn clear_label(mut self, label: impl Into<SharedString>) -> Self {
        self.clear_label = label.into();
        self
    }

    /// Controls whether arriving toasts fire `SweepController::trigger_gather_ripple`.
    pub fn gather(mut self, gather: bool) -> Self {
        self.gather = gather;
        self
    }

    /// Sets inset from top and right viewport edges in points (`16.0` by default).
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset.max(0.0);
        self
    }

    /// Sets stack width in points (`360.0` matching `22.5rem`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(200.0);
        self
    }

    /// Sets maximum simultaneously visible toasts (`4` by default).
    pub fn max_visible(mut self, max_visible: usize) -> Self {
        self.max_visible = max_visible.max(1);
        self
    }
}

/// Convenience constructor for [`GlassToaster`].
pub fn glass_toaster(store: ToastStore) -> GlassToaster {
    GlassToaster::new(store)
}

fn tone_icon(item: &ToastItem) -> Option<IconName> {
    if item.icon.is_some() {
        return item.icon;
    }
    match item.tone {
        ToastTone::Default => None,
        ToastTone::Success => Some(IconName::Check),
        ToastTone::Error => Some(IconName::X),
        ToastTone::Warning => Some(IconName::Flag),
        ToastTone::Info => Some(IconName::Bell),
    }
}

fn tone_accent(tone: ToastTone) -> AdaptiveColor {
    match tone {
        ToastTone::Default => tokens::foreground(),
        ToastTone::Success => tokens::kind_new(),
        ToastTone::Error => tokens::destructive(),
        ToastTone::Warning => tokens::kind_fixed(),
        ToastTone::Info => tokens::brand(),
    }
}

fn render_header_bar(
    store: ToastStore,
    title: SharedString,
    less_label: SharedString,
    clear_label: SharedString,
) -> AnyElement {
    let header_ctrl = GlassLayerController::new(
        DEFAULT_WIDTH_PT,
        HEADER_HEIGHT_PT,
        14.0,
        GlassOptics::FROSTED.frost_cover,
    );
    let header_ready = signal(false);
    let underlay = glass_underlay(
        header_ctrl,
        GlassUnderlayConfig {
            material: GlassMaterial::Frosted,
            optics: GlassOptics {
                corner_radius: 22.0,
                ..GlassOptics::FROSTED
            },
            pad: 14.0,
            render_scale: 0.5,
        },
        || tokens::background_rgb(dark()),
        || tokens::surface_rgb(dark()),
        header_ready,
    );

    let less_btn = view()
        .h(px(32.0))
        .px(px(12.0))
        .rounded(tokens::RADIUS_PILL)
        .flex_row()
        .items_center()
        .gap(px(4.0))
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(less_label.clone())
        .test_id("toast-show-less")
        .bg(move || tokens::surface().opacity(0.9))
        .border_1()
        .border_color(tokens::border_strong)
        .hover(|s| s.bg(tokens::accent))
        .on_press(move || store.set_expanded(false))
        .child(icon(IconName::ChevronUp, 13.0).text_color(tokens::foreground))
        .child(
            tokens::text_caption(text(less_label))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tokens::foreground),
        );

    let clear_btn = view()
        .w(px(32.0))
        .h(px(32.0))
        .rounded(tokens::RADIUS_PILL)
        .items_center()
        .justify_center()
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(clear_label)
        .test_id("toast-clear-all")
        .bg(move || tokens::surface().opacity(0.9))
        .border_1()
        .border_color(tokens::border_strong)
        .hover(|s| s.bg(tokens::accent))
        .on_press(move || store.dismiss_all())
        .child(icon(IconName::X, 13.0).text_color(tokens::foreground));

    view()
        .relative()
        .w_full()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .h(px(HEADER_HEIGHT_PT))
        .pl(px(14.0))
        .pr(px(6.0))
        .rounded(px(22.0))
        .border_1()
        .style_with(move |s| {
            if header_ready.get() {
                s.border_color(rgba(0x0000_0000)).bg(rgba(0x0000_0000))
            } else {
                s.border_color(tokens::border_strong())
                    .bg(tokens::surface().opacity(0.88))
            }
        })
        .on_layout(move |bounds: &Bounds<Points>| header_ctrl.sync_layout(bounds))
        .child(underlay)
        .child(
            text(title.clone())
                .flex_1()
                .min_w(px(0.0))
                .role(AccessibilityRole::Header)
                .label(title)
                .text_size(px(15.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tokens::foreground),
        )
        .child(less_btn)
        .child(clear_btn)
        .into_element()
}

fn drive_toast_motion(
    rank: Memo<usize>,
    status: Memo<ToastTransitionStatus>,
    store: ToastStore,
    enter_y: AnimatedValue,
    scale: AnimatedValue,
    opacity: AnimatedValue,
) {
    effect(move || {
        let r = rank.get();
        let st = status.get();
        let expanded = store.is_expanded();
        let base_scale = if expanded {
            1.0
        } else {
            (1.0 - (r as f32) * COLLAPSED_SCALE_STEP).max(0.82)
        };
        let (target_scale, target_opacity) = match st {
            ToastTransitionStatus::Starting | ToastTransitionStatus::Present => {
                let vis = if expanded || r < COLLAPSED_VISIBLE {
                    1.0
                } else {
                    0.0
                };
                (base_scale, vis)
            }
            ToastTransitionStatus::Ending => (base_scale * 1.03, 0.0),
        };
        animate_spring(&enter_y, 0.0, PRESS);
        animate_spring(&scale, target_scale, PRESS);
        animate_timing(&opacity, target_opacity, 180.0, Easing::EaseOut);
    });
}

fn build_toast_row(
    item: &ToastItem,
    card_ctrl: GlassLayerController,
    store: ToastStore,
    rank: Memo<usize>,
) -> View {
    let id = item.id;
    let interactive = computed(move || toast_card_is_interactive(rank.get(), store.is_expanded()));
    let mut text_col = view().flex_1().flex_col().gap(px(2.0)).child(
        tokens::text_body_sm(text(item.title.clone()))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(tokens::foreground),
    );
    if let Some(desc) = &item.description {
        text_col = text_col
            .child(tokens::text_ui(text(desc.clone())).text_color(tokens::muted_foreground));
    }

    let mut row = view().flex_1().flex_row().items_center().gap(px(12.0));
    if let Some(icon_name) = tone_icon(item) {
        let tone = item.tone;
        row = row.child(icon(icon_name, 16.0).text_color(move || tone_accent(tone)));
    }
    row = row.child(text_col);

    if let Some(action) = item.action.clone() {
        let on_press = action.on_press;
        let label = action.label;
        row = row.child(when(
            move || interactive.get(),
            move || {
                let on_press = on_press.clone();
                let label = label.clone();
                view()
                    .h(px(32.0))
                    .px(px(14.0))
                    .rounded(tokens::RADIUS_PILL)
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .role(AccessibilityRole::Button)
                    .bg(move || tokens::foreground().opacity(0.08))
                    .hover(|s| s.bg(move || tokens::foreground().opacity(0.15)))
                    .active(|s| s.opacity(0.85))
                    .on_press(move || {
                        card_ctrl.trigger_glow_pulse();
                        if let Some(cb) = &on_press {
                            cb();
                        }
                        store.dismiss(id);
                    })
                    .child(
                        tokens::text_ui(text(label))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(tokens::foreground),
                    )
            },
        ));
    }

    let dismiss_label: SharedString = format!("Dismiss {}", item.title).into();
    row.child(when(
        move || interactive.get(),
        move || {
            view()
                .w(px(24.0))
                .h(px(24.0))
                .rounded(tokens::RADIUS_PILL)
                .items_center()
                .justify_center()
                .cursor_pointer()
                .role(AccessibilityRole::Button)
                .label(dismiss_label.clone())
                .hover(|s| s.bg(move || tokens::foreground().opacity(0.10)))
                .on_press(move || store.dismiss(id))
                .child(
                    icon(IconName::X, 12.0)
                        .opacity(0.6)
                        .text_color(tokens::foreground),
                )
        },
    ))
}

fn render_toast_card(
    item: ToastItem,
    rank: Memo<usize>,
    status: Memo<ToastTransitionStatus>,
    store: ToastStore,
    width: f32,
) -> AnyElement {
    let card_ctrl = GlassLayerController::new(
        width,
        TOAST_HEIGHT_EST_PT,
        TOAST_PAD_PT,
        TOAST_OPTICS.frost_cover,
    );
    let card_ready = signal(false);
    let enter_y = animated_value(-12.0);
    let scale = animated_value(0.84);
    let opacity = animated_value(0.0);
    drive_toast_motion(rank, status, store, enter_y, scale, opacity);

    let underlay = glass_underlay(
        card_ctrl,
        GlassUnderlayConfig {
            material: GlassMaterial::Frosted,
            optics: TOAST_OPTICS,
            pad: TOAST_PAD_PT,
            render_scale: 0.5,
        },
        || tokens::background_rgb(dark()),
        || tokens::surface_rgb(dark()),
        card_ready,
    );
    let row = build_toast_row(&item, card_ctrl, store, rank);

    view()
        .absolute()
        .left(px(0.0))
        .right(px(0.0))
        .min_h(px(TOAST_HEIGHT_EST_PT))
        .py(px(12.0))
        .pl(px(16.0))
        .pr(px(12.0))
        .rounded(px(TOAST_RADIUS_PT))
        .border_1()
        .role(AccessibilityRole::Alert)
        .label(item.title)
        .bind_translate_y(&enter_y)
        .bind_scale(&scale)
        .bind_opacity(&opacity)
        .style_with(move |s| {
            let r = rank.get();
            let expanded = store.is_expanded();
            let top_pt = if expanded {
                (r as f32) * (TOAST_HEIGHT_EST_PT + TOAST_GAP_PT)
            } else {
                (r as f32) * COLLAPSED_PEEK_PT
            };
            let positioned = s.top(px(top_pt));
            let interactive = toast_card_is_interactive(r, expanded);
            let positioned = if interactive {
                positioned
            } else {
                positioned.pointer_events(PointerEvents::None)
            };
            if card_ready.get() {
                positioned
                    .border_color(rgba(0x0000_0000))
                    .bg(rgba(0x0000_0000))
            } else {
                positioned
                    .border_color(tokens::border_strong())
                    .bg(tokens::surface().opacity(0.92))
                    .shadow_lg()
            }
        })
        .on_layout(move |bounds: &Bounds<Points>| card_ctrl.sync_layout(bounds))
        .on_press(move || {
            if !store.is_expanded() && store.count() > 1 {
                store.set_expanded(true);
            }
        })
        .child(underlay)
        .child(row)
        .into_element()
}

fn build_toast_cards(
    store: ToastStore,
    visible_ids: Memo<Vec<ToastId>>,
    max_visible: usize,
    width: f32,
) -> AnyElement {
    each(
        move || visible_ids.get(),
        |id: &ToastId| *id,
        move |id_sig, _| {
            let id = id_sig.get_untracked();
            let snapshot = store
                .visible_items(max_visible)
                .into_iter()
                .find(|(item_id, _, _)| *item_id == id)
                .map(|(_, item, _)| item);
            let Some(item) = snapshot else {
                return view().into_element();
            };
            let rank = computed(move || {
                let list = store.visible_items(max_visible);
                let total = list.len();
                list.iter()
                    .position(|(item_id, _, _)| *item_id == id)
                    .map_or(0, |idx| total.saturating_sub(1 + idx))
            });
            let status = computed(move || {
                store
                    .visible_items(max_visible)
                    .into_iter()
                    .find(|(item_id, _, _)| *item_id == id)
                    .map_or(ToastTransitionStatus::Ending, |(_, _, st)| st)
            });
            render_toast_card(item, rank, status, store, width)
        },
    )
}

fn compute_cards_height(store: ToastStore) -> Points {
    let n = store.total_mounted();
    if n == 0 {
        return px(0.0);
    }
    if store.is_expanded() {
        px((n as f32) * (TOAST_HEIGHT_EST_PT + TOAST_GAP_PT))
    } else {
        let extra = n.saturating_sub(1).min(COLLAPSED_VISIBLE - 1) as f32;
        px(TOAST_HEIGHT_EST_PT + extra * COLLAPSED_PEEK_PT)
    }
}

impl IntoElement for GlassToaster {
    fn into_element(self) -> AnyElement {
        let store = self.store;
        store.bind_sweep(use_sweep());
        store.set_gather(self.gather);

        let ticker = set_interval(Duration::from_millis(TICK_INTERVAL_MS), move || {
            store.advance(now());
        });
        cleanup(move || ticker.cancel());

        let title = self.title;
        let less_label = self.less_label;
        let clear_label = self.clear_label;
        let offset = self.offset;
        let width = self.width;
        let max_visible = self.max_visible;

        let visible_ids = computed(move || {
            store
                .visible_items(max_visible)
                .into_iter()
                .map(|(id, _, _)| id)
                .collect::<Vec<_>>()
        });

        when(
            move || store.total_mounted() > 0,
            move || {
                let title_h = title.clone();
                let less_h = less_label.clone();
                let clear_h = clear_label.clone();
                let header = when(
                    move || store.is_expanded() && store.count() > 1,
                    move || {
                        render_header_bar(store, title_h.clone(), less_h.clone(), clear_h.clone())
                    },
                );
                let cards = build_toast_cards(store, visible_ids, max_visible, width);

                overlay()
                    .escape_only(true)
                    .on_cancel(move || {
                        if store.is_expanded() {
                            store.set_expanded(false);
                        } else {
                            store.dismiss_newest();
                        }
                    })
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::BoxNone)
                    .on_layout(move |bounds: &Bounds<Points>| {
                        store.set_viewport_width(bounds.size.width.0);
                    })
                    .child(
                        view()
                            .absolute()
                            .top(px(offset))
                            .right(px(offset))
                            .w(px(width))
                            .flex_col()
                            .gap(px(HEADER_GAP_PT))
                            .test_id("glass-toast-stack")
                            .child(header)
                            .child(
                                view()
                                    .relative()
                                    .w_full()
                                    .style_with(move |s| s.h(compute_cards_height(store)))
                                    .child(cards),
                            ),
                    )
            },
        )
        .into_element()
    }
}
