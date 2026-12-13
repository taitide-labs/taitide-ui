//! Liquid Glass range slider wrapping `nsh_base::slider()` with `control_lens.wgsl`.

use std::cell::Cell;
use std::rc::Rc;

use nsh_base::{SliderValue, slider};
use nsh_core::{TouchEvent, TouchPhase, prelude::*, time::Instant};

use crate::icons::{IconName, icon};
use crate::motion::{DRAG, PRESS, animate_spring};
use crate::tokens::{brand, foreground, muted_foreground, text_ui};
use crate::ui::control_lens::{ControlLensController, ControlLensOptics, control_lens_underlay};

#[cfg(test)]
mod tests;

const TRACK_DU: f32 = 32.0;
const REST_HALF: (f32, f32) = (66.0, 34.0);
const LENS_HALF: (f32, f32) = (122.5, 60.0);
const PRESS_LEAD_DU: f32 = 22.0;
const PAD_PT: f32 = 36.0;

/// Track thickness presets matching `RangeSlider.tsx` (`sm | md | lg | xl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum GlassSliderSize {
    /// `8pt` track height.
    Sm,
    /// `12pt` track height (default).
    #[default]
    Md,
    /// `18pt` track height.
    Lg,
    /// `26pt` track height.
    Xl,
}

impl GlassSliderSize {
    const fn track_height(self) -> f32 {
        match self {
            Self::Sm => 8.0,
            Self::Md => 12.0,
            Self::Lg => 18.0,
            Self::Xl => 26.0,
        }
    }

    const fn unit(self) -> f32 {
        self.track_height() / TRACK_DU
    }
}

/// Builder for [`GlassSlider`], a Liquid Glass range slider wrapping `nsh_base::slider()`.
pub struct GlassSlider {
    value: Option<Reactive<f64>>,
    default_value: f64,
    min: f64,
    max: f64,
    step: f64,
    disabled: Reactive<bool>,
    label: Option<Reactive<SharedString>>,
    show_value: bool,
    size: GlassSliderSize,
    color: Option<Reactive<AdaptiveColor>>,
    start_icon: Option<AnyElement>,
    end_icon: Option<AnyElement>,
    accessibility_label: Option<Reactive<SharedString>>,
    max_width: Option<Length>,
    on_change: Option<Rc<dyn Fn(f64)>>,
    on_change_end: Option<Rc<dyn Fn(f64)>>,
}

/// Creates a new [`GlassSlider`] builder.
pub fn glass_slider() -> GlassSlider {
    GlassSlider {
        value: None,
        default_value: 50.0,
        min: 0.0,
        max: 100.0,
        step: 1.0,
        disabled: Reactive::Static(false),
        label: None,
        show_value: true,
        size: GlassSliderSize::Md,
        color: None,
        start_icon: None,
        end_icon: None,
        accessibility_label: None,
        max_width: Some(px(448.0).into()),
        on_change: None,
        on_change_end: None,
    }
}

impl GlassSlider {
    /// Binds a controlled value.
    pub fn value(mut self, value: impl IntoReactive<f64>) -> Self {
        self.value = Some(value.into_reactive());
        self
    }

    /// Sets the initial value when uncontrolled (default `50.0`).
    pub fn default_value(mut self, value: f64) -> Self {
        self.default_value = value;
        self
    }

    /// Sets minimum value (default `0.0`).
    pub fn min(mut self, min: f64) -> Self {
        self.min = min;
        self
    }

    /// Sets maximum value (default `100.0`).
    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    /// Sets snap increment (default `1.0`).
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// Disables pointer and keyboard interaction.
    pub fn disabled(mut self, disabled: impl IntoReactive<bool>) -> Self {
        self.disabled = disabled.into_reactive();
        self
    }

    /// Sets an optional header label above the track.
    pub fn label(mut self, label: impl IntoReactive<SharedString>) -> Self {
        self.label = Some(label.into_reactive());
        self
    }

    /// Controls whether the live rounded value renders beside `label`.
    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    /// Sets track and thumb size preset.
    pub fn size(mut self, size: GlassSliderSize) -> Self {
        self.size = size;
        self
    }

    /// Sets custom active fill color (defaults to kit brand blue).
    pub fn color(mut self, color: impl IntoReactive<AdaptiveColor>) -> Self {
        self.color = Some(color.into_reactive());
        self
    }

    /// Sets a leading [`IconName`] beside the track.
    pub fn start_icon(mut self, name: IconName) -> Self {
        let sz = (self.size.track_height() + 4.0).max(14.0);
        self.start_icon = Some(icon(name, sz).into_element());
        self
    }

    /// Sets a trailing [`IconName`] beside the track.
    pub fn end_icon(mut self, name: IconName) -> Self {
        let sz = (self.size.track_height() + 4.0).max(14.0);
        self.end_icon = Some(icon(name, sz).into_element());
        self
    }

    /// Sets a custom leading element beside the track.
    pub fn start_slot(mut self, el: impl IntoElement) -> Self {
        self.start_icon = Some(el.into_element());
        self
    }

    /// Sets a custom trailing element beside the track.
    pub fn end_slot(mut self, el: impl IntoElement) -> Self {
        self.end_icon = Some(el.into_element());
        self
    }

    /// Sets the accessible label when `label` is omitted.
    pub fn accessibility_label(mut self, label: impl IntoReactive<SharedString>) -> Self {
        self.accessibility_label = Some(label.into_reactive());
        self
    }

    /// Sets maximum container width (`448pt` by default).
    pub fn max_w(mut self, width: impl Into<Length>) -> Self {
        self.max_width = Some(width.into());
        self
    }

    /// Registers callback invoked continuously as the value changes.
    pub fn on_change(mut self, f: impl Fn(f64) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Registers callback invoked when pointer release or keyboard step finishes.
    pub fn on_change_end(mut self, f: impl Fn(f64) + 'static) -> Self {
        self.on_change_end = Some(Rc::new(f));
        self
    }
}

impl IntoElement for GlassSlider {
    fn into_element(self) -> AnyElement {
        render_slider(self)
    }
}

#[derive(Clone, Copy)]
struct SliderLayout {
    size: GlassSliderSize,
    unit: f32,
    area_h: f32,
    optics: ControlLensOptics,
}

#[derive(Clone)]
struct SliderState {
    own: Signal<f64>,
    current: Memo<f64>,
    track_w: Signal<f32>,
    pressed: Signal<bool>,
    shader_ready: Signal<bool>,
    ctrl: ControlLensController,
    last_cx_du: Rc<Cell<f32>>,
}

fn render_slider(cfg: GlassSlider) -> AnyElement {
    let initial = cfg
        .value
        .as_ref()
        .map(|r| untracked(|| r.get()))
        .unwrap_or(cfg.default_value);
    let unit = cfg.size.unit();
    let area_h = REST_HALF.1 * 2.0 * unit + 8.0;
    let layout = SliderLayout {
        size: cfg.size,
        unit,
        area_h,
        optics: ControlLensOptics {
            unit,
            ..ControlLensOptics::SLIDER
        },
    };
    let state = build_slider_state(initial, &cfg, layout);

    let has_header = cfg.label.is_some() || cfg.show_value;
    let header_label = cfg.label.clone();
    let show_val = cfg.show_value;
    let disabled_rx = cfg.disabled.clone();
    let base_slider = build_base_slider(&cfg, &state, layout);
    let track_wrap = wrap_track_events(base_slider, &state, layout);

    view()
        .w_full()
        .when_some(cfg.max_width, |v, mw| v.max_w(mw))
        .flex_col()
        .gap_2()
        .style_with(move |s| {
            if disabled_rx.get() {
                s.opacity(0.45)
            } else {
                s
            }
        })
        .when(has_header, |v| {
            v.child(render_header(header_label, show_val, state.current))
        })
        .child(
            view()
                .w_full()
                .flex_row()
                .items_center()
                .gap(px(14.0))
                .when_some(cfg.start_icon, |v, el| {
                    v.child(
                        view()
                            .flex_shrink_0()
                            .text_color(muted_foreground)
                            .accessibility_elements_hidden(true)
                            .child(el),
                    )
                })
                .child(track_wrap)
                .when_some(cfg.end_icon, |v, el| {
                    v.child(
                        view()
                            .flex_shrink_0()
                            .text_color(muted_foreground)
                            .accessibility_elements_hidden(true)
                            .child(el),
                    )
                }),
        )
        .into_element()
}

fn build_slider_state(initial: f64, cfg: &GlassSlider, layout: SliderLayout) -> SliderState {
    let own = signal(initial);
    let value_rx = cfg.value.clone();
    let current = computed(move || {
        value_rx
            .as_ref()
            .map(Reactive::get)
            .unwrap_or_else(|| own.get())
    });

    let init_frac = slider_fraction(initial, cfg.min, cfg.max);
    let last_sample = stored((init_frac, nsh_core::time::now()));
    let init_cx = center_x_du(init_frac, 240.0, layout.unit, false);
    let state = SliderState {
        own,
        current,
        track_w: signal(240.0_f32),
        pressed: signal(false),
        shader_ready: signal(false),
        ctrl: ControlLensController::new(
            init_cx,
            (PAD_PT + layout.area_h * 0.5) / layout.unit,
            REST_HALF.0,
            REST_HALF.1,
        ),
        last_cx_du: Rc::new(Cell::new(init_cx)),
    };

    let cx_tracker = Rc::clone(&state.last_cx_du);
    let ctrl = state.ctrl;
    let track_w = state.track_w;
    let pressed = state.pressed;
    let min = cfg.min;
    let max = cfg.max;
    effect(move || {
        let frac = slider_fraction(current.get(), min, max);
        let w = track_w.get();
        let is_pressed = pressed.get();
        let cx_du = center_x_du(frac, w, layout.unit, is_pressed);
        cx_tracker.set(cx_du);
        ctrl.move_x(cx_du, is_pressed);
        ctrl.cy.set((PAD_PT + layout.area_h * 0.5) / layout.unit);
        apply_velocity_stretch(ctrl, frac, w / layout.unit, last_sample, is_pressed);
    });

    state
}

fn render_header(
    label: Option<Reactive<SharedString>>,
    show_value: bool,
    current: Memo<f64>,
) -> AnyElement {
    view()
        .w_full()
        .flex_row()
        .items_center()
        .justify_between()
        .px_1()
        .child(
            text(move || label.as_ref().map(Reactive::get).unwrap_or_default())
                .map(text_ui)
                .font_weight(FontWeight::MEDIUM)
                .text_color(foreground),
        )
        .when(show_value, |v| {
            v.child(
                text(move || format!("{}", current.get().round() as i64))
                    .map(text_ui)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(muted_foreground),
            )
        })
        .into_element()
}

fn build_base_slider(cfg: &GlassSlider, state: &SliderState, layout: SliderLayout) -> AnyElement {
    let thumb_w = REST_HALF.0 * 2.0 * layout.unit;
    let thumb_h = REST_HALF.1 * 2.0 * layout.unit;
    let track_h = layout.size.track_height();
    let current = state.current;
    let own = state.own;
    let is_controlled = cfg.value.is_some();
    let shader_ready = state.shader_ready;
    let pressed = state.pressed;
    let ctrl = state.ctrl;
    let color_rx = cfg.color.clone();
    let on_change = cfg.on_change.clone();
    let on_change_end = cfg.on_change_end.clone();
    let a11y_label = cfg
        .accessibility_label
        .clone()
        .or_else(|| cfg.label.clone());

    slider()
        .w_full()
        .value(computed(move || Some(SliderValue::Single(current.get()))))
        .default_value(SliderValue::Single(cfg.default_value))
        .min(cfg.min)
        .max(cfg.max)
        .step(cfg.step)
        .disabled(cfg.disabled.clone())
        .accessibility_label(computed(move || a11y_label.as_ref().map(Reactive::get)))
        .track_style(move |s| {
            s.w_full()
                .h(px(layout.area_h))
                .justify_center()
                .items_stretch()
                .cursor(Cursor::Grab)
        })
        .indicator_style(move |s| s.w_full().h(px(track_h)).rounded_full().bg(track_bg_color))
        .range_style(move |s| {
            let color_rx = color_rx.clone();
            s.rounded_full()
                .bg(move || color_rx.as_ref().map(Reactive::get).unwrap_or_else(brand))
        })
        .thumb_style(move |s| {
            s.w(px(thumb_w))
                .h(px(thumb_h))
                .rounded_full()
                .style_with(move |s| {
                    if shader_ready.get() {
                        s.bg(transparent_black())
                    } else {
                        s.bg(white()).border_1().border_color(rgba(0x0000001f))
                    }
                })
        })
        .on_change(move |val: &SliderValue| {
            let next = val.end();
            if !is_controlled {
                own.set(next);
            }
            if let Some(cb) = &on_change {
                cb(next);
            }
        })
        .on_change_end(move |val: &SliderValue| {
            let next = val.end();
            pressed.set(false);
            ctrl.set_pressed(false, dark(), REST_HALF, LENS_HALF);
            reset_stretch(ctrl);
            if let Some(cb) = &on_change_end {
                cb(next);
            }
        })
        .into_element()
}

fn wrap_track_events(
    slider_el: AnyElement,
    state: &SliderState,
    layout: SliderLayout,
) -> AnyElement {
    let track_w = state.track_w;
    let pressed = state.pressed;
    let shader_ready = state.shader_ready;
    let ctrl = state.ctrl;
    let move_cx = Rc::clone(&state.last_cx_du);
    let press_cx = Rc::clone(&state.last_cx_du);

    view()
        .relative()
        .flex_1()
        .h(px(layout.area_h))
        .justify_center()
        .on_layout(move |bounds: &Bounds<Points>| {
            let w = bounds.size.width.0.max(1.0);
            if (track_w.get_untracked() - w).abs() > 0.25 {
                track_w.set(w);
            }
        })
        .on_mouse_enter(move |_: &MouseEvent| ctrl.set_hovered(true))
        .on_mouse_leave(move |_: &MouseEvent| {
            ctrl.set_hovered(false);
            animate_spring(&ctrl.light_mix, 0.0, PRESS);
        })
        .on_mouse_move(move |e: &MouseEvent| {
            update_cursor_light(ctrl, e.position, layout.unit, layout.area_h, move_cx.get());
        })
        .on_touch(move |e: &TouchEvent| match e.phase {
            TouchPhase::Start => {
                pressed.set(true);
                ctrl.set_pressed(true, dark(), REST_HALF, LENS_HALF);
                if let Some(pt) = e.points.first() {
                    update_press_light(
                        ctrl,
                        pt.location,
                        layout.unit,
                        layout.area_h,
                        press_cx.get(),
                    );
                }
            }
            TouchPhase::Move => {}
            TouchPhase::End | TouchPhase::Cancel => {
                pressed.set(false);
                ctrl.set_pressed(false, dark(), REST_HALF, LENS_HALF);
                reset_stretch(ctrl);
            }
        })
        .child(slider_el)
        .child(control_lens_underlay(
            ctrl,
            layout.optics,
            PAD_PT,
            shader_ready,
        ))
        .into_element()
}

/// Maps `value` into a normalized `[0.0, 1.0]` fraction over `[min, max]`.
pub fn slider_fraction(value: f64, min: f64, max: f64) -> f64 {
    if !value.is_finite() || !min.is_finite() || !max.is_finite() || max <= min {
        return 0.0;
    }
    ((value - min) / (max - min)).clamp(0.0, 1.0)
}

/// Quantizes `raw` onto `[min, max]` snapped to `step` increments from `min`.
pub fn quantize_slider_value(raw: f64, min: f64, max: f64, step: f64) -> f64 {
    if !min.is_finite() || !max.is_finite() {
        return 0.0;
    }
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    let clamped = if raw.is_finite() {
        raw.clamp(lo, hi)
    } else {
        lo
    };
    if !step.is_finite() || step <= 0.0 {
        return clamped;
    }
    let k = ((clamped - lo) / step).round();
    (lo + k * step).clamp(lo, hi)
}

fn center_x_du(frac: f64, track_w_pt: f32, unit: f32, pressed: bool) -> f32 {
    let length_du = (track_w_pt / unit).max(1.0);
    let pc = if pressed { 1.0 } else { 0.0 };
    let half_w = REST_HALF.0 + (LENS_HALF.0 - REST_HALF.0) * pc;
    let inset = half_w * (1.0 - 0.44 * pc);
    let raw = frac as f32 * length_du - PRESS_LEAD_DU * pc;
    let clamped = raw.clamp(inset, (length_du - inset).max(inset));
    PAD_PT / unit + clamped
}

fn apply_velocity_stretch(
    ctrl: ControlLensController,
    frac: f64,
    length_du: f32,
    last_sample: Stored<(f64, Instant)>,
    is_pressed: bool,
) {
    let now = nsh_core::time::now();
    let (prev_frac, prev_at) = last_sample.replace((frac, now));
    if !is_pressed {
        return;
    }
    let dt = now.saturating_duration_since(prev_at).as_secs_f32();
    if !(0.001..=0.25).contains(&dt) {
        return;
    }
    let speed = ((frac - prev_frac) as f32 * length_du) / dt;
    let stretch = (speed * 3.0e-5 * 3.0).clamp(-0.04, 0.04);
    animate_spring(&ctrl.stretch_x, 1.0 + stretch.abs(), DRAG);
    animate_spring(&ctrl.stretch_y, 1.0 - stretch.abs() * 0.45, DRAG);
    animate_spring(&ctrl.shift_x, stretch * -60.0, DRAG);
}

fn reset_stretch(ctrl: ControlLensController) {
    animate_spring(&ctrl.stretch_x, 1.0, PRESS);
    animate_spring(&ctrl.stretch_y, 1.0, PRESS);
    animate_spring(&ctrl.shift_x, 0.0, PRESS);
}

fn update_cursor_light(
    ctrl: ControlLensController,
    local_pos: Point<Points>,
    unit: f32,
    area_h: f32,
    cx_du: f32,
) {
    let px_du = (PAD_PT + local_pos.x.0) / unit;
    let py_du = (PAD_PT + local_pos.y.0) / unit;
    let cy_du = (PAD_PT + area_h * 0.5) / unit;
    let dx = px_du - cx_du;
    let dy = py_du - cy_du;
    let len = dx.hypot(dy);
    if len > 0.5 {
        ctrl.light_dir_x.set(dx / len);
        ctrl.light_dir_y.set(dy / len);
        ctrl.light_mix.set(1.0);
    }
    ctrl.light_x.set(dx);
    ctrl.light_y.set(dy);
}

fn update_press_light(
    ctrl: ControlLensController,
    local_pos: Point<Points>,
    unit: f32,
    area_h: f32,
    cx_du: f32,
) {
    let px_du = (PAD_PT + local_pos.x.0) / unit;
    let py_du = (PAD_PT + local_pos.y.0) / unit;
    let cy_du = (PAD_PT + area_h * 0.5) / unit;
    ctrl.light_x.set(px_du - cx_du);
    ctrl.light_y.set(py_du - cy_du);
    ctrl.light_r.set(180.0);
}

fn track_bg_color() -> AdaptiveColor {
    AdaptiveColor::new(rgba(0x78788033), rgba(0x7878805c))
}
