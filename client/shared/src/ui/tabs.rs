//! Liquid Glass `GlassTabs` segmented control wrapping `nsh_base::tabs()` / `tab()` with a
//! traveling clear refracting glass lens (`SLIDE` spring across measured tab rects, press swell,
//! drag-across switching, and `GLOW` landing pulse).

#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::rc::Rc;

use nsh_base::{tab, tabs};
use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

use crate::icons::{IconName, icon};
use crate::motion::{DRAG, PRESS, SLIDE, animate_spring};
use crate::tokens::{RADIUS_PILL, foreground, muted_foreground, ring, stage_rgb, surface};
use crate::ui::glass_layer::{
    GlassLayerController, GlassMaterial, GlassOptics, GlassSize, GlassUnderlayConfig,
    glass_underlay,
};

const PAD_PT: f32 = 22.0;

/// Orientation of a [`GlassTabs`] segmented bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GlassTabsOrientation {
    /// Horizontal pill bar (`glass-tabs.tsx` default).
    #[default]
    Horizontal,
    /// Vertically stacked rounded segments.
    Vertical,
}

impl GlassTabsOrientation {
    fn to_axis(self) -> Axis {
        match self {
            Self::Horizontal => Axis::Horizontal,
            Self::Vertical => Axis::Vertical,
        }
    }
}

/// One selectable option inside [`GlassTabs`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlassTabOption {
    /// Stable option value written to the selection signal.
    pub value: SharedString,
    /// Visible label text.
    pub label: SharedString,
    /// Optional leading stroke icon.
    pub icon: Option<IconName>,
    /// Optional explicit accessible name (for icon-only tabs).
    pub accessibility_label: Option<SharedString>,
}

impl GlassTabOption {
    /// Creates a tab option with a value and display label.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            accessibility_label: None,
        }
    }

    /// Attaches a leading stroke icon to this tab option.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets an explicit accessible label for screen readers.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

#[derive(Clone, Copy)]
struct TabMetrics {
    height: f32,
    pad_x: f32,
    font: f32,
    gap: f32,
    icon: f32,
    stacked_radius: f32,
}

fn tab_metrics(size: GlassSize) -> TabMetrics {
    match size {
        GlassSize::Sm => TabMetrics {
            height: 28.0,
            pad_x: 12.0,
            font: 12.0,
            gap: 6.0,
            icon: 14.0,
            stacked_radius: 18.0,
        },
        GlassSize::Md => TabMetrics {
            height: 32.0,
            pad_x: 14.0,
            font: 13.0,
            gap: 6.0,
            icon: 16.0,
            stacked_radius: 20.0,
        },
        GlassSize::Lg | GlassSize::Xl => TabMetrics {
            height: 40.0,
            pad_x: 16.0,
            font: 14.0,
            gap: 8.0,
            icon: 16.0,
            stacked_radius: 24.0,
        },
    }
}

fn rgb_to_hsla(rgb: [f32; 3], a: f32) -> Hsla {
    Rgba {
        r: rgb[0],
        g: rgb[1],
        b: rgb[2],
        a,
    }
    .into()
}

fn track_bg() -> AdaptiveColor {
    AdaptiveColor::new(
        rgb_to_hsla([0.0, 0.0, 0.0], 0.055),
        rgb_to_hsla([1.0, 1.0, 1.0], 0.09),
    )
}

type RectTable = Rc<RefCell<Vec<Option<Bounds<Points>>>>>;
type TabChangeHandler = Option<Rc<dyn Fn(&SharedString)>>;

fn slide_lens_to_rect(
    ctrl: GlassLayerController,
    rect: Bounds<Points>,
    dragging: bool,
    pulse: bool,
) {
    let w = rect.size.width.0.max(1.0);
    let h = rect.size.height.0.max(1.0);
    let cx = PAD_PT + rect.origin.x.0 + w * 0.5;
    let cy = PAD_PT + rect.origin.y.0 + h * 0.5;
    let spec = if dragging { DRAG } else { SLIDE };

    animate_spring(&ctrl.cx, cx, spec);
    animate_spring(&ctrl.cy, cy, spec);
    animate_spring(&ctrl.hx, w * 0.5, spec);
    animate_spring(&ctrl.hy, h * 0.5, spec);
    ctrl.unit.set((h / 120.0).max(0.05));
    if pulse {
        ctrl.trigger_glow_pulse();
    }
}

fn find_option_index(options: &[GlassTabOption], value: &SharedString) -> Option<usize> {
    options.iter().position(|o| o.value == *value)
}

fn hit_test_tab(
    rects: &[Option<Bounds<Points>>],
    pos: Point<Points>,
    vertical: bool,
) -> Option<usize> {
    let coord = if vertical { pos.y.0 } else { pos.x.0 };
    for (idx, maybe_rect) in rects.iter().enumerate() {
        if let Some(rect) = maybe_rect {
            let (start, end) = if vertical {
                (rect.origin.y.0, rect.origin.y.0 + rect.size.height.0)
            } else {
                (rect.origin.x.0, rect.origin.x.0 + rect.size.width.0)
            };
            if coord >= start && coord <= end {
                return Some(idx);
            }
        }
    }
    None
}

/// Segmented control with a traveling clear refracting Liquid Glass lens.
pub struct GlassTabs {
    options: Vec<GlassTabOption>,
    value: Signal<SharedString>,
    size: GlassSize,
    orientation: GlassTabsOrientation,
    accessibility_label: Option<SharedString>,
    on_change: TabChangeHandler,
    test_id: Option<&'static str>,
}

impl GlassTabs {
    /// Creates a [`GlassTabs`] bound to a reactive selection [`Signal<SharedString>`].
    pub fn new(options: Vec<GlassTabOption>, value: Signal<SharedString>) -> Self {
        Self {
            options,
            value,
            size: GlassSize::Md,
            orientation: GlassTabsOrientation::Horizontal,
            accessibility_label: None,
            on_change: None,
            test_id: None,
        }
    }

    /// Sets the tab height and padding scale.
    pub fn size(mut self, size: GlassSize) -> Self {
        self.size = size;
        self
    }

    /// Sets horizontal or vertical tab arrangement.
    pub fn orientation(mut self, orientation: GlassTabsOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the accessible name of the tab list.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Registers a listener invoked whenever the selected tab changes.
    pub fn on_change(mut self, handler: impl Fn(&SharedString) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Sets a stable test identifier on the tab list.
    pub fn test_id(mut self, id: &'static str) -> Self {
        self.test_id = Some(id);
        self
    }
}

fn select_tab(next: &SharedString, value: Signal<SharedString>, on_change: &TabChangeHandler) {
    if value.get_untracked() != *next {
        value.set(next.clone());
        if let Some(cb) = on_change {
            cb(next);
        }
    }
}

fn bind_lens_follow_effect(
    options: Rc<Vec<GlassTabOption>>,
    value: Signal<SharedString>,
    rects: RectTable,
    ctrl: GlassLayerController,
    dragging: Signal<bool>,
) {
    let initialized = signal(false);
    effect(move || {
        let current = value.get();
        if let Some(idx) = find_option_index(&options, &current)
            && let Some(Some(rect)) = rects.borrow().get(idx).copied()
        {
            let pulse = initialized.get_untracked() && !dragging.get_untracked();
            slide_lens_to_rect(ctrl, rect, dragging.get_untracked(), pulse);
            initialized.set(true);
        }
    });
}

fn build_tab_item(
    idx: usize,
    opt: &GlassTabOption,
    metrics: TabMetrics,
    value: Signal<SharedString>,
    rects: RectTable,
    ctrl: GlassLayerController,
    on_change: TabChangeHandler,
) -> AnyElement {
    let opt_value = opt.value.clone();
    let opt_label = opt.label.clone();
    let selected_val = opt_value.clone();
    let press_val = opt_value.clone();
    let layout_val = opt_value.clone();

    let item = tab()
        .selected(move || value.get() == selected_val)
        .when_some(opt.accessibility_label.clone(), |t, l| {
            t.accessibility_label(l)
        })
        .relative()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(metrics.gap))
        .h(px(metrics.height))
        .px(px(metrics.pad_x))
        .rounded(RADIUS_PILL)
        .focus_visible(|s| s.outline(px(2.0)).outline_color(ring))
        .on_layout(move |bounds: &Bounds<Points>| {
            if let Some(slot) = rects.borrow_mut().get_mut(idx) {
                *slot = Some(*bounds);
            }
            if value.get_untracked() == layout_val {
                slide_lens_to_rect(ctrl, *bounds, false, false);
            }
        })
        .on_press(move |_: &()| select_tab(&press_val, value, &on_change));

    let item = match opt.icon {
        Some(name) => {
            let icon_val = opt_value.clone();
            item.child(icon(name, metrics.icon).text_color(move || {
                if value.get() == icon_val {
                    foreground()
                } else {
                    muted_foreground()
                }
            }))
        }
        None => item,
    };

    if opt_label.is_empty() {
        item.into_element()
    } else {
        item.child(
            text(opt_label)
                .text_size(px(metrics.font))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || {
                    if value.get() == opt_value {
                        foreground()
                    } else {
                        muted_foreground()
                    }
                }),
        )
        .into_element()
    }
}

struct TabsDragCtx {
    options: Rc<Vec<GlassTabOption>>,
    rects: RectTable,
    value: Signal<SharedString>,
    ctrl: GlassLayerController,
    dragging: Signal<bool>,
    vertical: bool,
    on_change: TabChangeHandler,
}

fn wrap_tabs_drag(bar: impl IntoElement, ctx: TabsDragCtx) -> AnyElement {
    let drag_x = animated_value(0.0);
    let dragging = ctx.dragging;
    let ctrl = ctx.ctrl;
    view()
        .flex_shrink_0()
        .pan_enabled(true)
        .pan_values(Some(&drag_x), None)
        .on_pan_start(move |_: &PanEvent| {
            dragging.set(true);
            animate_spring(&ctrl.stretch_x, 1.07, PRESS);
            animate_spring(&ctrl.stretch_y, 1.06, PRESS);
        })
        .on_pan_end(move |e: &PanEvent| {
            dragging.set(false);
            animate_spring(&ctrl.stretch_x, 1.0, PRESS);
            animate_spring(&ctrl.stretch_y, 1.0, PRESS);
            drag_x.set(0.0);
            if !e.cancelled {
                let current = ctx.value.get_untracked();
                if let Some(cur_idx) = find_option_index(&ctx.options, &current)
                    && let Some(Some(cur_rect)) = ctx.rects.borrow().get(cur_idx).copied()
                {
                    let target_pt = point(
                        px(cur_rect.origin.x.0 + cur_rect.size.width.0 * 0.5 + e.translation.x.0),
                        px(cur_rect.origin.y.0 + cur_rect.size.height.0 * 0.5 + e.translation.y.0),
                    );
                    if let Some(hit) = hit_test_tab(&ctx.rects.borrow(), target_pt, ctx.vertical)
                        && let Some(opt) = ctx.options.get(hit)
                    {
                        select_tab(&opt.value, ctx.value, &ctx.on_change);
                    }
                }
            }
        })
        .child(bar)
        .into_element()
}

impl IntoElement for GlassTabs {
    fn into_element(self) -> AnyElement {
        let metrics = tab_metrics(self.size);
        let vertical = self.orientation == GlassTabsOrientation::Vertical;
        let options = Rc::new(self.options);
        let rects: RectTable = Rc::new(RefCell::new(vec![None; options.len()]));
        let ctrl =
            GlassLayerController::new(72.0, metrics.height, PAD_PT, GlassOptics::LENS.frost_cover);
        let ready = signal(false);
        let dragging = signal(false);
        let value = self.value;
        let on_change = self.on_change;

        bind_lens_follow_effect(
            Rc::clone(&options),
            value,
            Rc::clone(&rects),
            ctrl,
            dragging,
        );

        let underlay = glass_underlay(
            ctrl,
            GlassUnderlayConfig {
                material: GlassMaterial::Clear,
                optics: GlassOptics::LENS,
                pad: PAD_PT,
                render_scale: 1.0,
            },
            move || stage_rgb(dark()),
            || [1.0, 1.0, 1.0],
            ready,
        );

        let corners = if vertical {
            px(metrics.stacked_radius)
        } else {
            RADIUS_PILL
        };

        let mut bar = tabs()
            .orientation(self.orientation.to_axis())
            .when_some(self.accessibility_label, |t, l| t.accessibility_label(l))
            .when_some(self.test_id, |t, id| t.test_id(id))
            .indicator_style(move |s| {
                if ready.get() {
                    s.hidden()
                } else {
                    s.top(px(4.0))
                        .bottom(px(4.0))
                        .rounded(RADIUS_PILL)
                        .bg(surface)
                        .shadow_sm()
                }
            })
            .relative()
            .flex_shrink_0()
            .when(vertical, |t| t.flex_col().items_stretch())
            .when(!vertical, |t| t.flex_row().items_center())
            .gap(px(4.0))
            .p(px(4.0))
            .rounded(corners)
            .bg(track_bg)
            .on_mouse_move({
                let opts = Rc::clone(&options);
                let rs = Rc::clone(&rects);
                let cb = on_change.clone();
                move |e: &MouseEvent| {
                    ctrl.on_mouse_move(e.position);
                    if dragging.get_untracked()
                        && let Some(hit) = hit_test_tab(&rs.borrow(), e.position, vertical)
                        && let Some(opt) = opts.get(hit)
                    {
                        select_tab(&opt.value, value, &cb);
                    }
                }
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                dragging.set(false);
                ctrl.on_hover_leave();
            })
            .child(underlay);

        for (idx, opt) in options.iter().enumerate() {
            bar = bar.child(build_tab_item(
                idx,
                opt,
                metrics,
                value,
                Rc::clone(&rects),
                ctrl,
                on_change.clone(),
            ));
        }

        wrap_tabs_drag(
            bar,
            TabsDragCtx {
                options,
                rects,
                value,
                ctrl,
                dragging,
                vertical,
                on_change,
            },
        )
    }
}

/// Convenience constructor for [`GlassTabs`].
pub fn glass_tabs(options: Vec<GlassTabOption>, value: Signal<SharedString>) -> GlassTabs {
    GlassTabs::new(options, value)
}
