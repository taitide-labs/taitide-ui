//! Liquid Glass `GlassSlideToConfirm` pill track with a draggable 1:1 refracting/mirroring glass
//! thumb (`pan_values`), press swell, threshold snap-back spring, completion lock + `GLOW` halo
//! pulse, and optional auto-reset timer (`reset_after_ms`).

#[cfg(test)]
mod tests;

use std::rc::Rc;
use std::time::Duration;

use nsh_core::prelude::*;

use crate::icons::{IconName, icon};
use crate::kernel::slide_to_confirm::{
    SlideConfirmConfig, SlideConfirmEffect, SlideConfirmEvent, SlideConfirmKernel,
    SlideConfirmPhase, SlideConfirmState, clamp_thumb_offset, compute_max_travel,
};
use crate::motion::{PRESS, SLIDE, animate_spring};

pub use crate::kernel::slide_to_confirm::{should_confirm_drag, slide_progress};
use crate::tokens::{
    BORDER_HAIRLINE, RADIUS_PILL, foreground, hex_rgb, muted_foreground, ring, stage_rgb,
};
use crate::ui::glass_layer::{
    GlassLayerController, GlassMaterial, GlassOptics, GlassSize, GlassUnderlayConfig,
    glass_underlay,
};

const THUMB_PAD_PT: f32 = 28.0;
const TRACK_INSET_PT: f32 = 4.0;

/// Lifecycle state of [`GlassSlideToConfirm`].
pub type GlassSlideState = SlideConfirmPhase;

#[derive(Clone, Copy)]
struct SlideMetrics {
    track_h: f32,
    thumb_d: f32,
    font: f32,
    icon: f32,
    stop_square: f32,
}

fn slide_metrics(size: GlassSize) -> SlideMetrics {
    match size {
        GlassSize::Sm => SlideMetrics {
            track_h: 40.0,
            thumb_d: 32.0,
            font: 13.0,
            icon: 16.0,
            stop_square: 12.0,
        },
        GlassSize::Md => SlideMetrics {
            track_h: 48.0,
            thumb_d: 40.0,
            font: 14.0,
            icon: 18.0,
            stop_square: 16.0,
        },
        GlassSize::Lg => SlideMetrics {
            track_h: 56.0,
            thumb_d: 48.0,
            font: 15.0,
            icon: 20.0,
            stop_square: 18.0,
        },
        GlassSize::Xl => SlideMetrics {
            track_h: 96.0,
            thumb_d: 88.0,
            font: 20.0,
            icon: 30.0,
            stop_square: 28.0,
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

fn thumb_optics(mirror: bool) -> GlassOptics {
    GlassOptics {
        corner_radius: 60.0,
        bevel: 48.0,
        refract: 34.0,
        magnify: 0.08,
        dispersion: 0.14,
        blur_center: 0.2,
        blur_edge: 1.8,
        frost_blur: 0.0,
        frost_cover: 0.85,
        rim: 0.62,
        fresnel: 0.08,
        mirror_line: if mirror { 1.0 } else { 0.4 },
        mirror_band: if mirror { 0.8 } else { 0.3 },
        mirror_reach: if mirror { 72.0 } else { 42.0 },
        mirror_gain: if mirror { 2.2 } else { 1.4 },
        border_width: 1.2,
        border_alpha: 0.26,
        ..GlassOptics::CLEAR
    }
}

fn track_bg() -> AdaptiveColor {
    AdaptiveColor::new(
        rgb_to_hsla([0.0, 0.0, 0.0], 0.06),
        rgb_to_hsla([1.0, 1.0, 1.0], 0.10),
    )
}

fn track_border() -> AdaptiveColor {
    AdaptiveColor::new(
        rgb_to_hsla([0.0, 0.0, 0.0], 0.06),
        rgb_to_hsla([1.0, 1.0, 1.0], 0.12),
    )
}

/// Slide-to-confirm pill track with a draggable Liquid Glass lens thumb.
pub struct GlassSlideToConfirm {
    label: SharedString,
    pending_label: Option<SharedString>,
    success_label: Option<SharedString>,
    size: GlassSize,
    threshold: f32,
    duration_ms: u64,
    reset_after_ms: u64,
    fill: bool,
    fill_rgb: [f32; 3],
    mirror: bool,
    icon: IconName,
    square_stop_icon: bool,
    disabled: bool,
    width: Option<f32>,
    test_id: Option<&'static str>,
    on_confirm: Option<Rc<dyn Fn()>>,
    on_reset: Option<Rc<dyn Fn()>>,
}

impl GlassSlideToConfirm {
    /// Creates a slide-to-confirm control with the instruction label.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            pending_label: None,
            success_label: None,
            size: GlassSize::Md,
            threshold: 0.9,
            duration_ms: 0,
            reset_after_ms: 0,
            fill: true,
            fill_rgb: hex_rgb(0x3291ff),
            mirror: false,
            icon: IconName::ChevronRight,
            square_stop_icon: false,
            disabled: false,
            width: None,
            test_id: None,
            on_confirm: None,
            on_reset: None,
        }
    }

    /// Sets the track/thumb height preset (`Xl` = `96pt` hero alarm track).
    pub fn size(mut self, size: GlassSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the label shown while pending.
    pub fn pending_label(mut self, label: impl Into<SharedString>) -> Self {
        self.pending_label = Some(label.into());
        self
    }

    /// Sets the label shown once confirmed (e.g. `Stopped` or `Sent`).
    pub fn success_label(mut self, label: impl Into<SharedString>) -> Self {
        self.success_label = Some(label.into());
        self
    }

    /// Sets the completion progress threshold (`0.4..=1.0`, default `0.9`).
    pub fn threshold(mut self, threshold: f32) -> Self {
        self.threshold = threshold.clamp(0.4, 1.0);
        self
    }

    /// Sets an optional pending spinner duration in milliseconds before landing in success.
    pub fn duration_ms(mut self, ms: u64) -> Self {
        self.duration_ms = ms;
        self
    }

    /// Automatically resets the thumb back to idle after `ms` milliseconds (`0` stays locked).
    pub fn reset_after_ms(mut self, ms: u64) -> Self {
        self.reset_after_ms = ms;
        self
    }

    /// Controls whether a colored trailing fill follows the thumb (`false` leaves the track bare).
    pub fn fill(mut self, enabled: bool) -> Self {
        self.fill = enabled;
        self
    }

    /// Sets the normalized RGB fill & success accent color.
    pub fn fill_rgb(mut self, rgb: [f32; 3]) -> Self {
        self.fill_rgb = rgb;
        self
    }

    /// Enables high-gain rim mirroring so nearby colored surfaces light the thumb's glass rim.
    pub fn mirror(mut self, enabled: bool) -> Self {
        self.mirror = enabled;
        self
    }

    /// Sets the thumb's resting stroke icon (default: [`IconName::ChevronRight`]).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    /// Draws a solid rounded square stop mark inside the thumb (for the alarm stop demo).
    pub fn square_stop_icon(mut self, enabled: bool) -> Self {
        self.square_stop_icon = enabled;
        self
    }

    /// Disables dragging and keyboard activation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets an explicit track width in points (otherwise stretches to parent width).
    pub fn width(mut self, width_pt: f32) -> Self {
        self.width = Some(width_pt);
        self
    }

    /// Sets a stable test identifier on the slide control.
    pub fn test_id(mut self, id: &'static str) -> Self {
        self.test_id = Some(id);
        self
    }

    /// Registers a callback invoked when the slide reaches confirmation.
    pub fn on_confirm(mut self, handler: impl Fn() + 'static) -> Self {
        self.on_confirm = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked when the control auto-resets back to idle.
    pub fn on_reset(mut self, handler: impl Fn() + 'static) -> Self {
        self.on_reset = Some(Rc::new(handler));
        self
    }
}

#[derive(Clone)]
struct SlideRuntime {
    kernel_state: Signal<SlideConfirmState>,
    state: Signal<GlassSlideState>,
    travel_denom: AnimatedValue,
    travel_scale: AnimatedValue,
    drag_x: AnimatedValue,
    thumb_ctrl: GlassLayerController,
    cfg: SlideConfirmConfig,
    on_confirm: Option<Rc<dyn Fn()>>,
    on_reset: Option<Rc<dyn Fn()>>,
}

impl SlideRuntime {
    fn dispatch(&self, event: SlideConfirmEvent) {
        let cur = self.kernel_state.get_untracked();
        let next = SlideConfirmKernel::transition(cur, event, self.cfg);
        self.kernel_state.set(next.state);
        if self.state.get_untracked() != next.state.phase {
            self.state.set(next.state.phase);
        }
        self.travel_denom.set(next.state.max_travel.max(1.0));
        self.travel_scale.set(next.state.max_travel);
        if matches!(event, SlideConfirmEvent::Resize { .. })
            && next.state.phase != GlassSlideState::Idle
        {
            self.drag_x.set(next.state.max_travel);
        }
        for eff in next.effects {
            self.apply_effect(eff);
        }
    }

    fn apply_effect(&self, effect: SlideConfirmEffect) {
        match effect {
            SlideConfirmEffect::SnapHome => {
                animate_spring(&self.drag_x, 0.0, SLIDE);
                self.thumb_ctrl.on_press_up(false);
                self.thumb_ctrl.set_frost(0.85);
            }
            SlideConfirmEffect::SnapToEnd { target_x } => {
                animate_spring(&self.drag_x, target_x, SLIDE);
                self.thumb_ctrl.on_press_up(false);
            }
            SlideConfirmEffect::SchedulePending {
                run_id,
                duration_ms,
            } => {
                let rt = self.clone();
                drop(set_timeout(Duration::from_millis(duration_ms), move || {
                    rt.dispatch(SlideConfirmEvent::PendingElapsed { run_id });
                }));
            }
            SlideConfirmEffect::NotifyConfirm => {
                self.thumb_ctrl.set_frost(1.0);
                self.thumb_ctrl.trigger_glow_pulse();
                if let Some(cb) = &self.on_confirm {
                    cb();
                }
            }
            SlideConfirmEffect::ScheduleReset {
                run_id,
                reset_after_ms,
            } => {
                let rt = self.clone();
                drop(set_timeout(
                    Duration::from_millis(reset_after_ms),
                    move || {
                        rt.dispatch(SlideConfirmEvent::ResetElapsed { run_id });
                    },
                ));
            }
            SlideConfirmEffect::NotifyReset => {
                if let Some(cb) = &self.on_reset {
                    cb();
                }
            }
        }
    }
}

fn build_thumb_glyph(
    state: Signal<GlassSlideState>,
    idle_icon: IconName,
    square_stop: bool,
    metrics: SlideMetrics,
    spin_deg: AnimatedValue,
) -> AnyElement {
    dynamic(move || {
        let cur = state.get();
        let ink = match cur {
            GlassSlideState::Success => AdaptiveColor::new(white(), rgb(0x0b0b0c)),
            GlassSlideState::Idle | GlassSlideState::Pending => foreground(),
        };
        match cur {
            GlassSlideState::Success => icon(IconName::Check, metrics.icon)
                .text_color(ink)
                .into_element(),
            GlassSlideState::Pending => view()
                .items_center()
                .justify_center()
                .bind_rotate(&spin_deg)
                .child(icon(IconName::RefreshCw, metrics.icon).text_color(ink))
                .into_element(),
            GlassSlideState::Idle => {
                if square_stop {
                    view()
                        .w(px(metrics.stop_square))
                        .h(px(metrics.stop_square))
                        .rounded(px(6.0))
                        .bg(ink)
                        .into_element()
                } else {
                    icon(idle_icon, metrics.icon).text_color(ink).into_element()
                }
            }
        }
    })
    .into_element()
}

fn bind_slide_spinner(state: Signal<GlassSlideState>, spin_deg: AnimatedValue) {
    effect(move || {
        if state.get() == GlassSlideState::Pending && !reduce_motion() {
            spin_deg.set(0.0);
            let spin = Animation::timing(&spin_deg, 360.0, Timing::new(720.0, Easing::Linear))
                .looped(None);
            drop(spin.start());
        } else {
            spin_deg.stop();
            spin_deg.set(0.0);
        }
    });
}

#[derive(Clone, Copy)]
struct SlideThumbSpec {
    metrics: SlideMetrics,
    mirror: bool,
    fill_rgb: [f32; 3],
    idle_icon: IconName,
    square_stop: bool,
}

fn build_slide_thumb(
    spec: SlideThumbSpec,
    state: Signal<GlassSlideState>,
    clamped_x: AnimatedNode,
    spin_deg: AnimatedValue,
    thumb_ctrl: GlassLayerController,
) -> View {
    let thumb_ready = signal(false);
    let optics = thumb_optics(spec.mirror);
    let fill_rgb = spec.fill_rgb;
    let thumb_underlay = glass_underlay(
        thumb_ctrl,
        GlassUnderlayConfig {
            material: GlassMaterial::Clear,
            optics,
            pad: THUMB_PAD_PT,
            render_scale: 1.0,
        },
        move || stage_rgb(dark()),
        move || {
            if state.get() == GlassSlideState::Success {
                fill_rgb
            } else if dark() {
                hex_rgb(0x2a2c31)
            } else {
                [1.0, 1.0, 1.0]
            }
        },
        thumb_ready,
    );
    let thumb_glyph = build_thumb_glyph(
        state,
        spec.idle_icon,
        spec.square_stop,
        spec.metrics,
        spin_deg,
    );

    view()
        .relative()
        .flex_shrink_0()
        .w(px(spec.metrics.thumb_d))
        .h(px(spec.metrics.thumb_d))
        .rounded(RADIUS_PILL)
        .items_center()
        .justify_center()
        .bind_translate_x(&clamped_x)
        .style_with(move |s| {
            if thumb_ready.get() {
                s.bg(transparent_black())
            } else if state.get() == GlassSlideState::Success {
                s.bg(AdaptiveColor::new(
                    rgb_to_hsla(fill_rgb, 1.0),
                    rgb_to_hsla(fill_rgb, 1.0),
                ))
                .shadow_md()
            } else {
                s.bg(AdaptiveColor::new(
                    rgb_to_hsla([1.0, 1.0, 1.0], 0.96),
                    rgb_to_hsla([0.22, 0.23, 0.26], 0.94),
                ))
                .shadow_md()
            }
        })
        .on_layout(move |bounds: &Bounds<Points>| thumb_ctrl.sync_layout(bounds))
        .child(thumb_underlay)
        .child(thumb_glyph)
}

fn build_slide_label_overlay(
    metrics: SlideMetrics,
    state: Signal<GlassSlideState>,
    idle: SharedString,
    pending: SharedString,
    success: SharedString,
) -> View {
    view()
        .absolute()
        .inset_0()
        .pl(px(metrics.track_h))
        .pr(px(16.0))
        .items_center()
        .justify_center()
        .pointer_events(PointerEvents::None)
        .child(
            text(move || match state.get() {
                GlassSlideState::Idle => idle.clone(),
                GlassSlideState::Pending => pending.clone(),
                GlassSlideState::Success => success.clone(),
            })
            .text_size(px(metrics.font))
            .font_weight(FontWeight::MEDIUM)
            .text_color(move || {
                if state.get() == GlassSlideState::Success {
                    foreground()
                } else {
                    muted_foreground()
                }
            }),
        )
}

fn build_slide_track(
    rt: SlideRuntime,
    metrics: SlideMetrics,
    label: SharedString,
    width: Option<f32>,
    disabled: bool,
    test_id: Option<&'static str>,
) -> View {
    let state = rt.state;
    let drag_x = rt.drag_x;
    let rt_layout = rt.clone();
    let rt_start = rt.clone();
    let rt_end = rt.clone();
    let rt_key = rt.clone();

    view()
        .relative()
        .flex_row()
        .items_center()
        .h(px(metrics.track_h))
        .when_some(width, |v, w| v.w(px(w)))
        .when(width.is_none(), |v| v.w_full())
        .p(px(TRACK_INSET_PT))
        .rounded(RADIUS_PILL)
        .border(BORDER_HAIRLINE)
        .border_color(track_border)
        .bg(track_bg)
        .focusable(!disabled)
        .disabled(disabled)
        .role(AccessibilityRole::Adjustable)
        .label(label)
        .when_some(test_id, |v, id| v.test_id(id))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(ring))
        .disabled_style(|s| s.opacity(0.4))
        .on_layout(move |bounds: &Bounds<Points>| {
            rt_layout.dispatch(SlideConfirmEvent::Resize {
                track_width: bounds.size.width.0,
                thumb_width: metrics.thumb_d,
                inset: TRACK_INSET_PT,
            });
        })
        .pan_enabled(move || !disabled && state.get() == GlassSlideState::Idle)
        .pan_values(Some(&drag_x), None)
        .on_pan_start(move |_: &PanEvent| {
            if !disabled && rt_start.state.get_untracked() == GlassSlideState::Idle {
                animate_spring(&rt_start.thumb_ctrl.stretch_x, 1.12, PRESS);
                animate_spring(&rt_start.thumb_ctrl.stretch_y, 1.12, PRESS);
                rt_start.thumb_ctrl.set_frost(0.06);
            }
        })
        .on_pan_end(move |e: &PanEvent| {
            if disabled || rt_end.state.get_untracked() != GlassSlideState::Idle {
                return;
            }
            let max_travel = rt_end.kernel_state.get_untracked().max_travel;
            let clamped = clamp_thumb_offset(e.translation.x.0, max_travel);
            rt_end.drag_x.set(clamped);
            rt_end.dispatch(SlideConfirmEvent::DragEnd {
                raw_dx: e.translation.x.0,
                velocity_x: e.velocity_x,
                cancelled: e.cancelled,
            });
        })
        .on_key_down(move |e: &KeyEvent| {
            if disabled || rt_key.state.get_untracked() != GlassSlideState::Idle {
                return;
            }
            let k = e.key.as_str();
            if k == "enter" || k == "space" || k == "end" {
                rt_key.dispatch(SlideConfirmEvent::Activate);
            }
        })
        .on_press(move |e: &PressEvent| {
            if !disabled && e.clicks == 0 {
                rt.dispatch(SlideConfirmEvent::Activate);
            }
        })
}

impl IntoElement for GlassSlideToConfirm {
    fn into_element(self) -> AnyElement {
        let metrics = slide_metrics(self.size);
        let init_width = self.width.unwrap_or(288.0);
        let init_travel = compute_max_travel(init_width, metrics.thumb_d, TRACK_INSET_PT);
        let kernel_state = signal(SlideConfirmState::new(
            init_width,
            metrics.thumb_d,
            TRACK_INSET_PT,
        ));
        let state = signal(GlassSlideState::Idle);
        let drag_x = animated_value(0.0);
        let travel_denom = animated_value(init_travel.max(1.0));
        let travel_scale = animated_value(init_travel);
        let clamped_x = drag_x
            .div(&travel_denom)
            .interpolate(&[0.0, 1.0], &[0.0, 1.0])
            .mul(&travel_scale);
        let spin_deg = animated_value(0.0);
        let thumb_ctrl =
            GlassLayerController::new(metrics.thumb_d, metrics.thumb_d, THUMB_PAD_PT, 0.85);
        bind_slide_spinner(state, spin_deg);

        let rt = SlideRuntime {
            kernel_state,
            state,
            travel_denom,
            travel_scale,
            drag_x,
            thumb_ctrl,
            cfg: SlideConfirmConfig {
                threshold: self.threshold,
                duration_ms: self.duration_ms,
                reset_after_ms: self.reset_after_ms,
                disabled: self.disabled,
            },
            on_confirm: self.on_confirm,
            on_reset: self.on_reset,
        };

        let fill_rgb = self.fill_rgb;
        let show_fill = self.fill;
        let thumb_spec = SlideThumbSpec {
            metrics,
            mirror: self.mirror,
            fill_rgb,
            idle_icon: self.icon,
            square_stop: self.square_stop_icon,
        };
        let thumb = build_slide_thumb(thumb_spec, state, clamped_x, spin_deg, thumb_ctrl);
        let label_overlay = build_slide_label_overlay(
            metrics,
            state,
            self.label.clone(),
            self.pending_label.unwrap_or_else(|| self.label.clone()),
            self.success_label.unwrap_or_else(|| self.label.clone()),
        );
        let fill_layer = when(
            move || show_fill && state.get() != GlassSlideState::Idle,
            move || {
                view()
                    .absolute()
                    .inset_0()
                    .rounded(RADIUS_PILL)
                    .bg(AdaptiveColor::new(
                        rgb_to_hsla(fill_rgb, 0.18),
                        rgb_to_hsla(fill_rgb, 0.24),
                    ))
                    .pointer_events(PointerEvents::None)
            },
        );

        build_slide_track(
            rt,
            metrics,
            self.label,
            self.width,
            self.disabled,
            self.test_id,
        )
        .child(fill_layer)
        .child(label_overlay)
        .child(thumb)
        .into_element()
    }
}

/// Convenience constructor for [`GlassSlideToConfirm`].
pub fn glass_slide_to_confirm(label: impl Into<SharedString>) -> GlassSlideToConfirm {
    GlassSlideToConfirm::new(label)
}
