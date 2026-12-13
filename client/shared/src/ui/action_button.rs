//! Liquid Glass `GlassActionButton` with detached `smin` arrow droplet, async pending/success
//! states, `GLOW` completion pulse, optional radial `SweepController` wave, and `reset_key`.

#[cfg(test)]
mod tests;

use std::rc::Rc;
use std::time::Duration;

use nsh_base::button;
use nsh_core::prelude::*;

use crate::icons::{IconName, icon};
use crate::motion::{DROPLET_IN, DROPLET_OUT, animate_spring};
use crate::sweep::{SweepFrom, WavePalette, WaveSweepConfig, use_sweep};
use crate::tokens::{
    BORDER_HAIRLINE, RADIUS_PILL, foreground, primary, primary_foreground, ring, stage_rgb,
};
use crate::ui::glass_layer::{
    GlassLayerController, GlassMaterial, GlassOptics, GlassSize, GlassUnderlayConfig,
    glass_underlay,
};

const PAD_PT: f32 = 34.0;
const DROP_GAP_RATIO: f32 = 0.34;
const DROP_RADIUS_DU: f32 = 58.0;
const DROP_K_APART: f32 = 8.0;
const DROP_K_MERGED: f32 = 36.0;

/// Lifecycle phase of a [`GlassActionButton`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GlassActionState {
    /// Detached arrow droplet floating apart to the right of the pill body.
    #[default]
    Idle,
    /// Droplet melted into the body with a spinning indicator.
    Pending,
    /// Action succeeded; check icon shown with swell + glow pulse.
    Success,
}

/// Optional full-screen radial/directional wave sweep triggered when the action completes.
#[derive(Clone)]
pub struct GlassActionSweepConfig {
    /// Wave origin (`SweepFrom::Center` expands radially from the button).
    pub from: SweepFrom,
    /// Wave color palette (`WavePalette::Ocean` blue or `WavePalette::Green`).
    pub palette: WavePalette,
    /// Whether the page behind the wave stays unchanged.
    pub same_screen: bool,
    /// Optional page-level state update run inside the wave swap callback.
    pub on_change: Option<Rc<dyn Fn()>>,
}

impl Default for GlassActionSweepConfig {
    fn default() -> Self {
        Self {
            from: SweepFrom::Center,
            palette: WavePalette::Ocean,
            same_screen: true,
            on_change: None,
        }
    }
}

impl GlassActionSweepConfig {
    /// Creates a center radial wave sweep with the chosen palette.
    pub fn center(palette: WavePalette) -> Self {
        Self {
            from: SweepFrom::Center,
            palette,
            same_screen: true,
            on_change: None,
        }
    }

    /// Sets the wave origin direction.
    pub fn from(mut self, from: SweepFrom) -> Self {
        self.from = from;
        self
    }

    /// Sets whether the underlying screen changes during the sweep.
    pub fn same_screen(mut self, same_screen: bool) -> Self {
        self.same_screen = same_screen;
        self
    }

    /// Attaches a state swap callback invoked at the wave transition seam.
    pub fn on_change(mut self, f: impl Fn() + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self.same_screen = false;
        self
    }
}

#[derive(Clone, Copy)]
struct ActionMetrics {
    height: f32,
    pad_left: f32,
    merged_right: f32,
    apart_extra: f32,
    font: f32,
    icon: f32,
}

fn action_metrics(size: GlassSize) -> ActionMetrics {
    match size {
        GlassSize::Sm => ActionMetrics {
            height: 32.0,
            pad_left: 16.0,
            merged_right: 30.0,
            apart_extra: 22.0,
            font: 13.0,
            icon: 14.0,
        },
        GlassSize::Md => ActionMetrics {
            height: 40.0,
            pad_left: 20.0,
            merged_right: 36.0,
            apart_extra: 29.0,
            font: 14.0,
            icon: 16.0,
        },
        GlassSize::Lg | GlassSize::Xl => ActionMetrics {
            height: 48.0,
            pad_left: 24.0,
            merged_right: 42.0,
            apart_extra: 36.0,
            font: 15.0,
            icon: 18.0,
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

fn action_optics(material: GlassMaterial, tint: Option<f32>) -> (GlassOptics, f32) {
    let mut optics = match material {
        GlassMaterial::Clear => GlassOptics::CLEAR,
        GlassMaterial::Tinted => GlassOptics::TINTED,
        GlassMaterial::Frosted => GlassOptics::FROSTED,
    };
    let frost = match (material, tint) {
        (GlassMaterial::Tinted, _) => 1.0,
        (_, Some(t)) => t.clamp(0.0, 1.0),
        (GlassMaterial::Clear | GlassMaterial::Frosted, None) => optics.frost_cover,
    };
    optics.frost_cover = frost;
    (optics, frost)
}

fn resolve_action_tint(
    material: GlassMaterial,
    base_tint: Option<[f32; 3]>,
    success_tint: Option<[f32; 3]>,
    is_success: bool,
    is_dark: bool,
) -> [f32; 3] {
    if is_success && let Some(rgb) = success_tint {
        return rgb;
    }
    if let Some(rgb) = base_tint {
        return rgb;
    }
    match material {
        GlassMaterial::Clear | GlassMaterial::Frosted => [1.0, 1.0, 1.0],
        GlassMaterial::Tinted => {
            if is_dark {
                [0.957, 0.957, 0.961]
            } else {
                [0.043, 0.043, 0.047]
            }
        }
    }
}

fn droplet_targets(width: f32, height: f32, apart: bool) -> (f32, f32, f32, f32, f32) {
    let w = width.max(height + 12.0);
    let h = height.max(1.0);
    let unit = (h / 120.0).max(0.05);
    let cap = h;
    let gap = h * DROP_GAP_RATIO;
    let body_hx = if apart {
        ((w - cap - gap) * 0.5).max(h * 0.5)
    } else {
        w * 0.5
    };
    let body_x_du = if apart {
        -(cap + gap) * 0.5 / unit
    } else {
        0.0
    };
    let drop_x_du = if apart {
        (w * 0.5 - cap * 0.5) / unit
    } else {
        0.0
    };
    let drop_r = if apart { DROP_RADIUS_DU } else { 0.0 };
    let drop_k = if apart { DROP_K_APART } else { DROP_K_MERGED };
    (body_hx, body_x_du, drop_x_du, drop_r, drop_k)
}

fn snap_droplet_geometry(ctrl: GlassLayerController, width: f32, height: f32, apart: bool) {
    let (body_hx, body_x_du, drop_x_du, drop_r, drop_k) = droplet_targets(width, height, apart);
    ctrl.hx.set(body_hx);
    ctrl.body_x.set(body_x_du);
    ctrl.drop_x.set(drop_x_du);
    ctrl.drop_r.set(drop_r);
    ctrl.drop_k.set(drop_k);
}

fn sync_droplet_geometry(ctrl: GlassLayerController, width: f32, height: f32, apart: bool) {
    let spec = if apart { DROPLET_OUT } else { DROPLET_IN };
    let (body_hx, body_x_du, drop_x_du, drop_r, drop_k) = droplet_targets(width, height, apart);
    animate_spring(&ctrl.hx, body_hx, spec);
    animate_spring(&ctrl.body_x, body_x_du, spec);
    animate_spring(&ctrl.drop_x, drop_x_du, spec);
    animate_spring(&ctrl.drop_r, drop_r, spec);
    animate_spring(&ctrl.drop_k, drop_k, spec);
}

/// Async action pill button with a melting/splitting liquid glass arrow droplet.
pub struct GlassActionButton {
    label: SharedString,
    pending_label: Option<SharedString>,
    success_label: Option<SharedString>,
    error_label: Option<SharedString>,
    material: GlassMaterial,
    size: GlassSize,
    icon: IconName,
    tint: Option<f32>,
    tint_rgb: Option<[f32; 3]>,
    success_tint_rgb: Option<[f32; 3]>,
    text_color: Option<AdaptiveColor>,
    success_text_color: Option<AdaptiveColor>,
    duration_ms: u64,
    reset_after_ms: u64,
    reset_key: Option<Signal<u64>>,
    sweep: Option<GlassActionSweepConfig>,
    action_fn: Option<Rc<dyn Fn() -> bool>>,
    on_complete: Option<Rc<dyn Fn()>>,
    on_error: Option<Rc<dyn Fn()>>,
    disabled: bool,
    test_id: Option<&'static str>,
}

impl GlassActionButton {
    /// Creates a new [`GlassActionButton`] with the idle label.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            pending_label: None,
            success_label: None,
            error_label: None,
            material: GlassMaterial::Clear,
            size: GlassSize::Md,
            icon: IconName::ArrowRight,
            tint: None,
            tint_rgb: None,
            success_tint_rgb: None,
            text_color: None,
            success_text_color: None,
            duration_ms: 1400,
            reset_after_ms: 0,
            reset_key: None,
            sweep: None,
            action_fn: None,
            on_complete: None,
            on_error: None,
            disabled: false,
            test_id: None,
        }
    }

    /// Sets the label displayed while the action is running.
    pub fn pending_label(mut self, label: impl Into<SharedString>) -> Self {
        self.pending_label = Some(label.into());
        self
    }

    /// Sets the label displayed after the action succeeds.
    pub fn success_label(mut self, label: impl Into<SharedString>) -> Self {
        self.success_label = Some(label.into());
        self
    }

    /// Sets the label displayed after a failed action until the next press.
    pub fn error_label(mut self, label: impl Into<SharedString>) -> Self {
        self.error_label = Some(label.into());
        self
    }

    /// Sets the surface material (`Clear`, `Tinted`, or `Frosted`).
    pub fn material(mut self, material: GlassMaterial) -> Self {
        self.material = material;
        self
    }

    /// Sets the pill size preset.
    pub fn size(mut self, size: GlassSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the idle droplet icon (default: [`IconName::ArrowRight`]).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    /// Sets the clear/frosted tint cover (`0.0..=1.0`).
    pub fn tint(mut self, tint: f32) -> Self {
        self.tint = Some(tint.clamp(0.0, 1.0));
        self
    }

    /// Sets a custom normalized RGB tint color for idle/pending states.
    pub fn tint_rgb(mut self, rgb: [f32; 3]) -> Self {
        self.tint_rgb = Some(rgb);
        self
    }

    /// Sets a custom normalized RGB tint color for the success state.
    pub fn success_tint_rgb(mut self, rgb: [f32; 3]) -> Self {
        self.success_tint_rgb = Some(rgb);
        self
    }

    /// Overrides the idle/pending ink color.
    pub fn text_color(mut self, color: AdaptiveColor) -> Self {
        self.text_color = Some(color);
        self
    }

    /// Overrides the success ink color.
    pub fn success_text_color(mut self, color: AdaptiveColor) -> Self {
        self.success_text_color = Some(color);
        self
    }

    /// Sets how long the pending phase lasts in milliseconds (`0` completes immediately).
    pub fn duration_ms(mut self, ms: u64) -> Self {
        self.duration_ms = ms;
        self
    }

    /// Automatically splits the droplet back off `ms` milliseconds after success (`0` stays merged).
    pub fn reset_after_ms(mut self, ms: u64) -> Self {
        self.reset_after_ms = ms;
        self
    }

    /// Binds a reactive reset counter; incrementing it splits the droplet back off cleanly.
    pub fn reset_key(mut self, key: Signal<u64>) -> Self {
        self.reset_key = Some(key);
        self
    }

    /// Configures an optional full-screen `SweepController` wave on completion.
    pub fn sweep(mut self, config: GlassActionSweepConfig) -> Self {
        self.sweep = Some(config);
        self
    }

    /// Registers a predicate run on press; returning `false` triggers the error fallback path.
    pub fn on_action(mut self, f: impl Fn() -> bool + 'static) -> Self {
        self.action_fn = Some(Rc::new(f));
        self
    }

    /// Registers a callback invoked when the action lands in [`GlassActionState::Success`].
    pub fn on_complete(mut self, f: impl Fn() + 'static) -> Self {
        self.on_complete = Some(Rc::new(f));
        self
    }

    /// Registers a callback invoked when the action fails.
    pub fn on_error(mut self, f: impl Fn() + 'static) -> Self {
        self.on_error = Some(Rc::new(f));
        self
    }

    /// Disables pointer and keyboard activation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets a stable test identifier.
    pub fn test_id(mut self, id: &'static str) -> Self {
        self.test_id = Some(id);
        self
    }
}

#[derive(Clone)]
struct ActionRuntime {
    state: Signal<GlassActionState>,
    failed: Signal<bool>,
    run_id: Signal<u64>,
    bounds_sig: Signal<Bounds<Points>>,
    ctrl: GlassLayerController,
    duration_ms: u64,
    reset_after_ms: u64,
    sweep_cfg: Option<GlassActionSweepConfig>,
    action_fn: Option<Rc<dyn Fn() -> bool>>,
    on_complete: Option<Rc<dyn Fn()>>,
    on_error: Option<Rc<dyn Fn()>>,
}

impl ActionRuntime {
    fn land_success(&self, id: u64) {
        if self.run_id.get_untracked() != id {
            return;
        }
        let finish = {
            let state = self.state;
            let ctrl = self.ctrl;
            let on_complete = self.on_complete.clone();
            let reset_after = self.reset_after_ms;
            let run_id = self.run_id;
            let bounds_sig = self.bounds_sig;
            move || {
                state.set(GlassActionState::Success);
                ctrl.trigger_glow_pulse();
                if let Some(cb) = &on_complete {
                    cb();
                }
                if reset_after > 0 {
                    drop(set_timeout(Duration::from_millis(reset_after), move || {
                        if run_id.get_untracked() == id {
                            state.set(GlassActionState::Idle);
                            let b = bounds_sig.get_untracked();
                            sync_droplet_geometry(ctrl, b.size.width.0, b.size.height.0, true);
                        }
                    }));
                }
            }
        };

        if let Some(cfg) = &self.sweep_cfg {
            let b = self.bounds_sig.get_untracked();
            let rect = [b.origin.x.0, b.origin.y.0, b.size.width.0, b.size.height.0];
            let wave_cfg = WaveSweepConfig {
                source_rect: rect,
                from: cfg.from,
                palette: cfg.palette,
                same_screen: cfg.same_screen,
            };
            let on_change = cfg.on_change.clone();
            if let Some(sweep_ctrl) = use_sweep() {
                sweep_ctrl.trigger_wave_sweep(wave_cfg, move || {
                    finish();
                    if let Some(change) = &on_change {
                        change();
                    }
                });
                return;
            }
            finish();
            if let Some(change) = &on_change {
                change();
            }
            return;
        }
        finish();
    }

    fn trigger(&self) {
        if self.state.get_untracked() != GlassActionState::Idle {
            return;
        }
        let next_id = self.run_id.get_untracked().wrapping_add(1);
        self.run_id.set(next_id);
        self.failed.set(false);
        self.state.set(GlassActionState::Pending);
        let b = self.bounds_sig.get_untracked();
        sync_droplet_geometry(self.ctrl, b.size.width.0, b.size.height.0, false);

        let succeeded = self.action_fn.as_ref().is_none_or(|f| f());
        let rt = self.clone();
        let complete = move || {
            if rt.run_id.get_untracked() != next_id {
                return;
            }
            if succeeded {
                rt.land_success(next_id);
            } else {
                rt.state.set(GlassActionState::Idle);
                rt.failed.set(true);
                let b = rt.bounds_sig.get_untracked();
                sync_droplet_geometry(rt.ctrl, b.size.width.0, b.size.height.0, true);
                if let Some(cb) = &rt.on_error {
                    cb();
                }
            }
        };

        if self.duration_ms == 0 {
            complete();
        } else {
            drop(set_timeout(
                Duration::from_millis(self.duration_ms),
                complete,
            ));
        }
    }
}

fn build_droplet_icon(
    state: Signal<GlassActionState>,
    idle_icon: IconName,
    icon_size: f32,
    ink_fn: Rc<dyn Fn() -> AdaptiveColor>,
    spin_deg: AnimatedValue,
) -> AnyElement {
    dynamic(move || {
        let ink = ink_fn();
        match state.get() {
            GlassActionState::Idle => icon(idle_icon, icon_size).text_color(ink).into_element(),
            GlassActionState::Pending => view()
                .items_center()
                .justify_center()
                .bind_rotate(&spin_deg)
                .child(icon(IconName::RefreshCw, icon_size).text_color(ink))
                .into_element(),
            GlassActionState::Success => icon(IconName::Check, icon_size)
                .text_color(ink)
                .into_element(),
        }
    })
    .into_element()
}

fn bind_spinner_effect(state: Signal<GlassActionState>, spin_deg: AnimatedValue) {
    effect(move || {
        if state.get() == GlassActionState::Pending && !reduce_motion() {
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

fn bind_reset_effect(
    reset_key: Option<Signal<u64>>,
    state: Signal<GlassActionState>,
    failed: Signal<bool>,
    run_id: Signal<u64>,
    bounds_sig: Signal<Bounds<Points>>,
    ctrl: GlassLayerController,
) {
    if let Some(rk) = reset_key {
        let last = signal(rk.get_untracked());
        effect(move || {
            let current = rk.get();
            if current != last.get_untracked() {
                last.set(current);
                run_id.update(|id| *id = id.wrapping_add(1));
                state.set(GlassActionState::Idle);
                failed.set(false);
                let b = bounds_sig.get_untracked();
                sync_droplet_geometry(ctrl, b.size.width.0, b.size.height.0, true);
            }
        });
    }
}

fn fallback_action_colors(
    material: GlassMaterial,
    base_tint: Option<[f32; 3]>,
    success_tint: Option<[f32; 3]>,
    is_success: bool,
) -> (AdaptiveColor, AdaptiveColor) {
    let bg = match material {
        GlassMaterial::Clear | GlassMaterial::Frosted => AdaptiveColor::new(
            rgb_to_hsla([1.0, 1.0, 1.0], 0.65),
            rgb_to_hsla([1.0, 1.0, 1.0], 0.12),
        ),
        GlassMaterial::Tinted => {
            let chosen = if is_success {
                success_tint.or(base_tint)
            } else {
                base_tint
            };
            match chosen {
                Some(rgb) => AdaptiveColor::new(rgb_to_hsla(rgb, 1.0), rgb_to_hsla(rgb, 1.0)),
                None => primary(),
            }
        }
    };
    let border = match material {
        GlassMaterial::Clear | GlassMaterial::Frosted => AdaptiveColor::new(
            rgb_to_hsla([0.0, 0.0, 0.0], 0.10),
            rgb_to_hsla([1.0, 1.0, 1.0], 0.16),
        ),
        GlassMaterial::Tinted => AdaptiveColor::new(transparent_black(), transparent_black()),
    };
    (bg, border)
}

struct ActionLabelSet {
    idle: SharedString,
    pending: SharedString,
    success: SharedString,
    error: SharedString,
}

struct ActionHostConfig {
    rt: ActionRuntime,
    labels: ActionLabelSet,
    metrics: ActionMetrics,
    material: GlassMaterial,
    base_tint: Option<[f32; 3]>,
    success_tint: Option<[f32; 3]>,
    ink_fn: Rc<dyn Fn() -> AdaptiveColor>,
    ready: Signal<bool>,
    disabled: bool,
    test_id: Option<&'static str>,
}

fn build_action_children(
    metrics: ActionMetrics,
    state: Signal<GlassActionState>,
    failed: Signal<bool>,
    labels: ActionLabelSet,
    ink_fn: Rc<dyn Fn() -> AdaptiveColor>,
    droplet_icon: AnyElement,
) -> (AnyElement, View, View) {
    let label_text = move || match state.get() {
        GlassActionState::Pending => labels.pending.clone(),
        GlassActionState::Success => labels.success.clone(),
        GlassActionState::Idle => {
            if failed.get() {
                labels.error.clone()
            } else {
                labels.idle.clone()
            }
        }
    };
    let text_el = text(label_text)
        .text_size(px(metrics.font))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(move || ink_fn())
        .into_element();
    let spacer = view().flex_shrink_0().style_with(move |s| {
        let extra = if state.get() == GlassActionState::Idle {
            metrics.apart_extra
        } else {
            0.0
        };
        s.w(px(extra))
    });
    let droplet_slot = view()
        .absolute()
        .top(px(0.0))
        .right(px(0.0))
        .w(px(metrics.height))
        .h(px(metrics.height))
        .items_center()
        .justify_center()
        .pointer_events(PointerEvents::None)
        .child(droplet_icon);
    (text_el, spacer, droplet_slot)
}

fn build_action_host(
    cfg: ActionHostConfig,
    underlay: AnyElement,
    droplet_icon: AnyElement,
) -> AnyElement {
    let hovered = signal(false);
    let pointer_pos = signal(point(px(110.0), px(cfg.metrics.height * 0.5)));
    let state = cfg.rt.state;
    let bounds_sig = cfg.rt.bounds_sig;
    let ctrl = cfg.rt.ctrl;
    let a11y_label = cfg.labels.idle.clone();
    let (label_el, spacer, droplet_slot) = build_action_children(
        cfg.metrics,
        state,
        cfg.rt.failed,
        cfg.labels,
        cfg.ink_fn,
        droplet_icon,
    );
    let disabled = cfg.disabled;
    let material = cfg.material;
    let base_tint = cfg.base_tint;
    let success_tint = cfg.success_tint;
    let ready = cfg.ready;
    let rt = cfg.rt;

    button()
        .disabled(disabled)
        .busy(move || state.get() == GlassActionState::Pending)
        .accessibility_label(a11y_label)
        .when_some(cfg.test_id, |b, id| b.test_id(id))
        .relative()
        .flex_row()
        .items_center()
        .flex_shrink_0()
        .h(px(cfg.metrics.height))
        .pl(px(cfg.metrics.pad_left))
        .pr(px(cfg.metrics.merged_right))
        .rounded(RADIUS_PILL)
        .border(BORDER_HAIRLINE)
        .style_with(move |s| {
            if ready.get() {
                s.bg(transparent_black()).border_color(transparent_black())
            } else {
                let (bg, border) = fallback_action_colors(
                    material,
                    base_tint,
                    success_tint,
                    state.get() == GlassActionState::Success,
                );
                s.bg(bg).border_color(border).shadow_sm()
            }
        })
        .focus_visible(|s| s.outline(px(2.0)).outline_color(ring))
        .disabled_style(|s| s.opacity(0.4))
        .on_layout(move |bounds: &Bounds<Points>| {
            bounds_sig.set(*bounds);
            ctrl.sync_layout(bounds);
            snap_droplet_geometry(
                ctrl,
                bounds.size.width.0,
                bounds.size.height.0,
                state.get_untracked() == GlassActionState::Idle,
            );
            pointer_pos.set(point(
                px(bounds.size.width.0 * 0.5),
                px(bounds.size.height.0 * 0.5),
            ));
        })
        .on_mouse_enter(move |_: &MouseEvent| {
            if !disabled {
                hovered.set(true);
                ctrl.on_hover_enter();
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            hovered.set(false);
            ctrl.on_hover_leave();
        })
        .on_mouse_move(move |e: &MouseEvent| {
            if !disabled {
                pointer_pos.set(e.position);
                ctrl.on_mouse_move(e.position);
            }
        })
        .on_press_down(move || {
            if !disabled && state.get_untracked() == GlassActionState::Idle {
                ctrl.on_press_down(pointer_pos.get_untracked(), true, dark());
            }
        })
        .on_press_up(move || ctrl.on_press_up(hovered.get_untracked()))
        .on_press(move || {
            if !disabled {
                rt.trigger();
            }
        })
        .child(underlay)
        .child(label_el)
        .child(spacer)
        .child(droplet_slot)
        .into_element()
}

impl IntoElement for GlassActionButton {
    fn into_element(self) -> AnyElement {
        let metrics = action_metrics(self.size);
        let (optics, initial_frost) = action_optics(self.material, self.tint);
        let ctrl = GlassLayerController::new(220.0, metrics.height, PAD_PT, initial_frost);
        let ready = signal(false);
        let state = signal(GlassActionState::Idle);
        let failed = signal(false);
        let run_id = signal(0_u64);
        let bounds_sig = signal(Bounds::new(
            point(px(0.0), px(0.0)),
            size(px(220.0), px(metrics.height)),
        ));
        let spin_deg = animated_value(0.0);

        bind_spinner_effect(state, spin_deg);
        bind_reset_effect(self.reset_key, state, failed, run_id, bounds_sig, ctrl);

        let material = self.material;
        let base_tint = self.tint_rgb;
        let success_tint = self.success_tint_rgb;
        let underlay = glass_underlay(
            ctrl,
            GlassUnderlayConfig {
                material,
                optics,
                pad: PAD_PT,
                render_scale: 1.0,
            },
            move || stage_rgb(dark()),
            move || {
                resolve_action_tint(
                    material,
                    base_tint,
                    success_tint,
                    state.get() == GlassActionState::Success,
                    dark(),
                )
            },
            ready,
        );

        let base_ink = self.text_color.unwrap_or_else(|| match material {
            GlassMaterial::Clear | GlassMaterial::Frosted => foreground(),
            GlassMaterial::Tinted => match base_tint {
                Some(_) => AdaptiveColor::new(white(), white()),
                None => primary_foreground(),
            },
        });
        let success_ink = self.success_text_color.unwrap_or(base_ink);
        let ink_fn: Rc<dyn Fn() -> AdaptiveColor> = Rc::new(move || {
            if state.get() == GlassActionState::Success {
                success_ink
            } else {
                base_ink
            }
        });

        let labels = ActionLabelSet {
            pending: self.pending_label.unwrap_or_else(|| self.label.clone()),
            success: self.success_label.unwrap_or_else(|| self.label.clone()),
            error: self.error_label.unwrap_or_else(|| self.label.clone()),
            idle: self.label,
        };
        let rt = ActionRuntime {
            state,
            failed,
            run_id,
            bounds_sig,
            ctrl,
            duration_ms: self.duration_ms,
            reset_after_ms: self.reset_after_ms,
            sweep_cfg: self.sweep,
            action_fn: self.action_fn,
            on_complete: self.on_complete,
            on_error: self.on_error,
        };
        let droplet_icon =
            build_droplet_icon(state, self.icon, metrics.icon, Rc::clone(&ink_fn), spin_deg);

        build_action_host(
            ActionHostConfig {
                rt,
                labels,
                metrics,
                material,
                base_tint,
                success_tint,
                ink_fn,
                ready,
                disabled: self.disabled,
                test_id: self.test_id,
            },
            underlay,
            droplet_icon,
        )
    }
}

/// Convenience constructor for [`GlassActionButton`].
pub fn glass_action_button(label: impl Into<SharedString>) -> GlassActionButton {
    GlassActionButton::new(label)
}
