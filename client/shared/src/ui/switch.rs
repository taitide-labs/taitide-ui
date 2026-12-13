//! Liquid Glass toggle switch wrapping `nsh_base::switch()` with `control_lens.wgsl`.

use std::rc::Rc;
use std::time::Duration;

use nsh_base::switch;
use nsh_core::{TouchEvent, TouchPhase, prelude::*};

use crate::motion::{DRAG, SpringSpec, animate_spring};
use crate::tokens::{brand, foreground, muted_foreground, text_caption, text_ui};
use crate::ui::control_lens::{ControlLensController, ControlLensOptics, control_lens_underlay};

#[cfg(test)]
mod tests;

const TRACK_DU: (f32, f32) = (137.0, 60.0);
const KNOB_DU: (f32, f32) = (81.0, 51.0);
const KNOB_PAD_DU: f32 = (TRACK_DU.1 - KNOB_DU.1) * 0.5;
const TRAVEL_DU: f32 = TRACK_DU.0 - KNOB_DU.0 - KNOB_PAD_DU * 2.0;
const LENS_SCALE: f32 = 1.55;
const PAD_PT: f32 = 28.0;
const FLICK_SPEED_PT_PER_MS: f32 = 0.11;
const KNOB_BOUNCE_SPRING: SpringSpec = SpringSpec {
    omega: 15.0,
    zeta: 0.70,
};

/// Switch size presets matching `Switch.tsx` (`sm | md | lg`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum GlassSwitchSize {
    /// `22pt` track height.
    Sm,
    /// `28pt` track height (default).
    #[default]
    Md,
    /// `36pt` track height.
    Lg,
}

impl GlassSwitchSize {
    const fn track_height(self) -> f32 {
        match self {
            Self::Sm => 22.0,
            Self::Md => 28.0,
            Self::Lg => 36.0,
        }
    }

    const fn unit(self) -> f32 {
        self.track_height() / TRACK_DU.1
    }
}

/// Side of the track where the label and description sit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum GlassSwitchLabelSide {
    /// Label to the left of the switch track.
    Left,
    /// Label to the right of the switch track (default).
    #[default]
    Right,
}

/// Builder for [`GlassSwitch`], a Liquid Glass toggle switch wrapping `nsh_base::switch()`.
pub struct GlassSwitch {
    checked: Option<Reactive<bool>>,
    default_checked: bool,
    disabled: Reactive<bool>,
    label: Option<Reactive<SharedString>>,
    description: Option<Reactive<SharedString>>,
    color: Option<AdaptiveColor>,
    size: GlassSwitchSize,
    label_side: GlassSwitchLabelSide,
    accessibility_label: Option<Reactive<SharedString>>,
    on_change: Option<Rc<dyn Fn(bool)>>,
}

/// Creates a new [`GlassSwitch`] builder.
pub fn glass_switch() -> GlassSwitch {
    GlassSwitch {
        checked: None,
        default_checked: false,
        disabled: Reactive::Static(false),
        label: None,
        description: None,
        color: None,
        size: GlassSwitchSize::Md,
        label_side: GlassSwitchLabelSide::Right,
        accessibility_label: None,
        on_change: None,
    }
}

impl GlassSwitch {
    /// Binds a controlled checked state.
    pub fn checked(mut self, checked: impl IntoReactive<bool>) -> Self {
        self.checked = Some(checked.into_reactive());
        self
    }

    /// Sets initial state when uncontrolled (default `false`).
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    /// Disables presses and keyboard activation.
    pub fn disabled(mut self, disabled: impl IntoReactive<bool>) -> Self {
        self.disabled = disabled.into_reactive();
        self
    }

    /// Sets primary label beside the switch.
    pub fn label(mut self, label: impl IntoReactive<SharedString>) -> Self {
        self.label = Some(label.into_reactive());
        self
    }

    /// Sets secondary descriptive line beneath `label`.
    pub fn description(mut self, description: impl IntoReactive<SharedString>) -> Self {
        self.description = Some(description.into_reactive());
        self
    }

    /// Sets custom track accent color when checked (defaults to kit brand blue).
    pub fn color(mut self, color: impl Into<AdaptiveColor>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Sets track dimensions preset.
    pub fn size(mut self, size: GlassSwitchSize) -> Self {
        self.size = size;
        self
    }

    /// Sets label placement relative to the track.
    pub fn label_side(mut self, side: GlassSwitchLabelSide) -> Self {
        self.label_side = side;
        self
    }

    /// Sets accessible label when `label` is omitted.
    pub fn accessibility_label(mut self, label: impl IntoReactive<SharedString>) -> Self {
        self.accessibility_label = Some(label.into_reactive());
        self
    }

    /// Registers callback invoked when toggled via click, Space/Return, or swipe/flick.
    pub fn on_change(mut self, f: impl Fn(bool) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl IntoElement for GlassSwitch {
    fn into_element(self) -> AnyElement {
        render_switch(self)
    }
}

#[derive(Clone, Copy)]
struct DragState {
    start_x: f32,
    last_x: f32,
    last_t_ms: f64,
    start_pos: f32,
    moved: bool,
}

#[derive(Clone, Copy)]
struct SwitchGeom {
    unit: f32,
    track_w: f32,
    track_h: f32,
    knob_w: f32,
    knob_h: f32,
    pad_px: f32,
    travel_pt: f32,
    rest_half: (f32, f32),
    lens_half: (f32, f32),
    optics: ControlLensOptics,
}

impl SwitchGeom {
    fn from_size(size: GlassSwitchSize) -> Self {
        let unit = size.unit();
        let rest_half = (KNOB_DU.0 * 0.5, KNOB_DU.1 * 0.5);
        Self {
            unit,
            track_w: TRACK_DU.0 * unit,
            track_h: TRACK_DU.1 * unit,
            knob_w: KNOB_DU.0 * unit,
            knob_h: KNOB_DU.1 * unit,
            pad_px: KNOB_PAD_DU * unit,
            travel_pt: TRAVEL_DU * unit,
            rest_half,
            lens_half: (rest_half.0 * LENS_SCALE, rest_half.1 * LENS_SCALE),
            optics: ControlLensOptics {
                unit,
                rest_height: KNOB_DU.1,
                corner_radius: 999.0,
                refraction: 26.0,
                ..ControlLensOptics::SWITCH
            },
        }
    }
}

fn render_switch(cfg: GlassSwitch) -> AnyElement {
    let initial = cfg
        .checked
        .as_ref()
        .map(|r| untracked(|| r.get()))
        .unwrap_or(cfg.default_checked);
    let own = signal(initial);
    let checked_rx = cfg.checked.clone();
    let is_controlled = checked_rx.is_some();
    let current = computed(move || {
        checked_rx
            .as_ref()
            .map(Reactive::get)
            .unwrap_or_else(|| own.get())
    });

    let geom = SwitchGeom::from_size(cfg.size);
    let start_pos = if initial { 1.0 } else { 0.0 };
    let ctrl = ControlLensController::new(
        knob_cx_du(start_pos, geom.unit),
        (PAD_PT + geom.track_h * 0.5) / geom.unit,
        geom.rest_half.0,
        geom.rest_half.1,
    );

    let track_progress = animated_value(start_pos);
    let thumb_x = animated_value(start_pos * geom.travel_pt);
    let pressed = signal(false);
    let drag_pos = signal(None::<f32>);
    let shader_ready = signal(false);
    let pulse_gen = stored(0_u64);

    effect(move || {
        let drag = drag_pos.get();
        let pos = drag.unwrap_or_else(|| if current.get() { 1.0 } else { 0.0 });
        let is_drag = drag.is_some();
        let spec = if is_drag { DRAG } else { KNOB_BOUNCE_SPRING };
        animate_spring(&track_progress, pos, spec);
        animate_spring(&thumb_x, pos * geom.travel_pt, spec);
        ctrl.move_x(knob_cx_du(pos, geom.unit), is_drag);
    });

    let disabled_check = cfg.disabled.clone();
    let on_change = cfg.on_change.clone();
    let commit_toggle: Rc<dyn Fn(bool)> = Rc::new(move |next: bool| {
        if untracked(|| disabled_check.get()) {
            return;
        }
        let changed = next != untracked(|| current.get());
        if !is_controlled {
            own.set(next);
        }
        if changed {
            trigger_cross_lens_pulse(ctrl, pressed, pulse_gen, geom.rest_half, geom.lens_half);
            if let Some(cb) = &on_change {
                cb(next);
            }
        }
    });

    let is_left = cfg.label_side == GlassSwitchLabelSide::Left;
    let disabled_touch = cfg.disabled.clone();
    let disabled_hover = cfg.disabled.clone();
    let disabled_opacity = cfg.disabled.clone();
    let track_visual = render_track_visual(
        cfg.color,
        geom,
        is_left,
        track_progress,
        thumb_x,
        ctrl,
        shader_ready,
    );
    let base_switch = build_base_switch(cfg, current, geom, Rc::clone(&commit_toggle));
    let drag_state = stored(None::<DragState>);

    wrap_switch_events(SwitchWrapCtx {
        base_switch,
        track_visual,
        disabled_opacity,
        disabled_hover,
        disabled_touch,
        current,
        geom,
        pressed,
        drag_pos,
        drag_state,
        ctrl,
        commit_toggle,
    })
}

struct SwitchWrapCtx {
    base_switch: AnyElement,
    track_visual: AnyElement,
    disabled_opacity: Reactive<bool>,
    disabled_hover: Reactive<bool>,
    disabled_touch: Reactive<bool>,
    current: Memo<bool>,
    geom: SwitchGeom,
    pressed: Signal<bool>,
    drag_pos: Signal<Option<f32>>,
    drag_state: Stored<Option<DragState>>,
    ctrl: ControlLensController,
    commit_toggle: Rc<dyn Fn(bool)>,
}

fn wrap_switch_events(ctx: SwitchWrapCtx) -> AnyElement {
    let SwitchWrapCtx {
        base_switch,
        track_visual,
        disabled_opacity,
        disabled_hover,
        disabled_touch,
        current,
        geom,
        pressed,
        drag_pos,
        drag_state,
        ctrl,
        commit_toggle,
    } = ctx;

    view()
        .relative()
        .style_with(move |s| {
            if disabled_opacity.get() {
                s.opacity(0.4)
            } else {
                s
            }
        })
        .on_mouse_enter(move |_: &MouseEvent| {
            if !untracked(|| disabled_hover.get()) {
                ctrl.set_hovered(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| ctrl.set_hovered(false))
        .on_touch(move |e: &TouchEvent| {
            handle_switch_touch(
                e,
                TouchCtx {
                    disabled: untracked(|| disabled_touch.get()),
                    current,
                    geom,
                    pressed,
                    drag_pos,
                    drag_state,
                    ctrl,
                    commit_toggle: commit_toggle.as_ref(),
                },
            );
        })
        .child(track_visual)
        .child(base_switch)
        .into_element()
}

fn render_track_visual(
    color: Option<AdaptiveColor>,
    geom: SwitchGeom,
    is_left: bool,
    track_progress: AnimatedValue,
    thumb_x: AnimatedValue,
    ctrl: ControlLensController,
    shader_ready: Signal<bool>,
) -> AnyElement {
    let active_color = color.unwrap_or_else(brand);
    let track_bg =
        track_progress.interpolate_colors(&[0.0, 1.0], &[track_off_color(), active_color]);

    view()
        .absolute()
        .top(px(0.0))
        .w(px(geom.track_w))
        .h(px(geom.track_h))
        .when(is_left, |v| v.right(px(0.0)))
        .when(!is_left, |v| v.left(px(0.0)))
        .pointer_events(PointerEvents::None)
        .child(
            view()
                .w(px(geom.track_w))
                .h(px(geom.track_h))
                .rounded_full()
                .flex_row()
                .items_center()
                .px(px(geom.pad_px))
                .bind_background(&track_bg)
                .child(when(
                    move || !shader_ready.get(),
                    move || {
                        view()
                            .w(px(geom.knob_w))
                            .h(px(geom.knob_h))
                            .rounded_full()
                            .bg(white())
                            .border_1()
                            .border_color(rgba(0x0000001a))
                            .bind_translate_x(&thumb_x)
                    },
                )),
        )
        .child(control_lens_underlay(
            ctrl,
            geom.optics,
            PAD_PT,
            shader_ready,
        ))
        .into_element()
}

fn build_base_switch(
    cfg: GlassSwitch,
    current: Memo<bool>,
    geom: SwitchGeom,
    commit_toggle: Rc<dyn Fn(bool)>,
) -> AnyElement {
    let is_left = cfg.label_side == GlassSwitchLabelSide::Left;
    let has_labels = cfg.label.is_some() || cfg.description.is_some();
    let a11y_label = cfg.accessibility_label.or_else(|| cfg.label.clone());
    let label_rx = cfg.label;
    let desc_rx = cfg.description;

    switch()
        .checked(current)
        .disabled(cfg.disabled)
        .accessibility_label(computed(move || a11y_label.as_ref().map(Reactive::get)))
        .map(|s| {
            if is_left {
                s.flex_row_reverse()
            } else {
                s.flex_row()
            }
        })
        .items_center()
        .gap_3()
        .track_style(move |s| {
            s.w(px(geom.track_w))
                .h(px(geom.track_h))
                .rounded_full()
                .flex_row()
                .items_center()
                .px(px(geom.pad_px))
                .cursor(Cursor::Pointer)
        })
        .thumb_style(move |s| s.w(px(geom.knob_w)).h(px(geom.knob_h)).rounded_full())
        .on_change(move |next: &bool| commit_toggle(*next))
        .when(has_labels, |s| {
            s.child(render_label_block(label_rx, desc_rx))
        })
        .into_element()
}

fn render_label_block(
    label: Option<Reactive<SharedString>>,
    description: Option<Reactive<SharedString>>,
) -> AnyElement {
    let has_label = label.is_some();
    let has_desc = description.is_some();
    view()
        .flex_col()
        .gap(px(1.0))
        .when(has_label, |v| {
            v.child(
                text(move || label.as_ref().map(Reactive::get).unwrap_or_default())
                    .map(text_ui)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(foreground),
            )
        })
        .when(has_desc, |v| {
            v.child(
                text(move || description.as_ref().map(Reactive::get).unwrap_or_default())
                    .map(text_caption)
                    .text_color(muted_foreground),
            )
        })
        .into_element()
}

#[derive(Clone, Copy)]
struct TouchCtx<'a> {
    disabled: bool,
    current: Memo<bool>,
    geom: SwitchGeom,
    pressed: Signal<bool>,
    drag_pos: Signal<Option<f32>>,
    drag_state: Stored<Option<DragState>>,
    ctrl: ControlLensController,
    commit_toggle: &'a dyn Fn(bool),
}

fn handle_switch_touch(e: &TouchEvent, ctx: TouchCtx<'_>) {
    let TouchCtx {
        disabled,
        current,
        geom,
        pressed,
        drag_pos,
        drag_state,
        ctrl,
        commit_toggle,
    } = ctx;
    if disabled {
        return;
    }
    let Some(pt) = e.points.first() else {
        return;
    };
    let x = pt.page.x.0;
    match e.phase {
        TouchPhase::Start => {
            pressed.set(true);
            ctrl.set_pressed(true, dark(), geom.rest_half, geom.lens_half);
            drag_state.replace(Some(DragState {
                start_x: x,
                last_x: x,
                last_t_ms: e.timestamp,
                start_pos: if untracked(|| current.get()) {
                    1.0
                } else {
                    0.0
                },
                moved: false,
            }));
        }
        TouchPhase::Move => {
            let Some(mut state) = drag_state.get() else {
                return;
            };
            let dx = x - state.start_x;
            if dx.abs() >= 3.0 {
                state.moved = true;
            }
            if state.moved && geom.travel_pt > 0.0 {
                let next_pos = (state.start_pos + dx / geom.travel_pt).clamp(0.0, 1.0);
                drag_pos.set(Some(next_pos));
            }
            state.last_x = x;
            state.last_t_ms = e.timestamp;
            drag_state.replace(Some(state));
        }
        TouchPhase::End => {
            pressed.set(false);
            let state = drag_state.replace(None);
            let dragged_pos = drag_pos.get_untracked();
            drag_pos.set(None);
            ctrl.set_pressed(false, dark(), geom.rest_half, geom.lens_half);
            if let Some(state) = state
                && state.moved
            {
                let dt_ms = (e.timestamp - state.last_t_ms).max(1.0);
                let speed = (x - state.last_x) / dt_ms as f32;
                let next = if speed.abs() >= FLICK_SPEED_PT_PER_MS {
                    speed > 0.0
                } else {
                    dragged_pos.unwrap_or(state.start_pos) > 0.5
                };
                commit_toggle(next);
            }
        }
        TouchPhase::Cancel => {
            pressed.set(false);
            drag_state.replace(None);
            drag_pos.set(None);
            ctrl.set_pressed(false, dark(), geom.rest_half, geom.lens_half);
        }
    }
}

fn trigger_cross_lens_pulse(
    ctrl: ControlLensController,
    pressed: Signal<bool>,
    pulse_gen: Stored<u64>,
    rest_half: (f32, f32),
    lens_half: (f32, f32),
) {
    let pulse_id = pulse_gen.get().wrapping_add(1);
    pulse_gen.replace(pulse_id);
    ctrl.set_pressed(true, dark(), rest_half, lens_half);
    drop(set_timeout(Duration::from_millis(180), move || {
        if pulse_gen.get() == pulse_id && !pressed.get_untracked() {
            ctrl.set_pressed(false, dark(), rest_half, lens_half);
        }
    }));
}

fn knob_cx_du(pos: f32, unit: f32) -> f32 {
    PAD_PT / unit + KNOB_PAD_DU + KNOB_DU.0 * 0.5 + pos * TRAVEL_DU
}

fn track_off_color() -> AdaptiveColor {
    AdaptiveColor::new(rgba(0x78788029), rgba(0x78788052))
}
