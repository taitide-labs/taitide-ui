//! Liquid Glass frosted text field (`GlassInput`) and rising validation pill (`GlassInputError`).

use std::rc::Rc;
use std::time::Duration;

use nsh_base::input;
use nsh_core::{
    TouchEvent, TouchPhase,
    element::{Keyframe, KeyframeTiming, LayoutCurve, LayoutTransition},
    prelude::*,
};

use crate::icons::{IconName, icon};
use crate::motion::{
    BUD_BODY, BUD_IN, BUD_OUT, LIGHT_FADE, LIGHT_RISE, animate_raw_spring, animate_spring,
    animate_timing, spring_omega_zeta,
};
use crate::tokens::{background_rgb, brand, foreground, muted_foreground, surface_rgb};
use crate::ui::glass_layer::{
    GlassLayerController, GlassMaterial, GlassOptics, GlassUnderlayConfig, glass_underlay,
};

#[cfg(test)]
mod tests;

type TextCallback = Rc<dyn Fn(String)>;
type UnitCallback = Rc<dyn Fn()>;
type ShownCallback = Rc<dyn Fn(bool)>;

const PAD_PT: f32 = 24.0;
const APART_FACTOR: f32 = 1.25;
const FOLLOW_OFFSET_PT: f32 = 6.0;

const INPUT_OPTICS: GlassOptics = GlassOptics {
    saturation: 1.55,
    rim: 0.56,
    inner: 0.08,
    top_refl: 0.20,
    caustic: 0.06,
    shadow: 0.14,
    shadow_soft: 28.0,
    shadow_offset: 14.0,
    shadow_flush: 1.0,
    mirror_line: 0.25,
    mirror_band: 0.20,
    border_width: 0.85,
    border_alpha: 0.22,
    ..GlassOptics::FROSTED
};

/// Height and typography presets matching `glass-input.tsx` (`sm | md | lg`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum GlassInputSize {
    /// `32pt` tall, `12pt` horizontal padding.
    Sm,
    /// `40pt` tall, `16pt` horizontal padding (default).
    #[default]
    Md,
    /// `48pt` tall, `18pt` horizontal padding.
    Lg,
}

impl GlassInputSize {
    const fn height(self) -> f32 {
        match self {
            Self::Sm => 32.0,
            Self::Md => 40.0,
            Self::Lg => 48.0,
        }
    }

    const fn pad_x(self) -> f32 {
        match self {
            Self::Sm => 12.0,
            Self::Md => 16.0,
            Self::Lg => 18.0,
        }
    }

    const fn text_pt(self) -> f32 {
        match self {
            Self::Sm => 13.0,
            Self::Md => 14.0,
            Self::Lg => 16.0,
        }
    }
}

/// Visual surface mode for [`GlassInput`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum GlassInputMaterial {
    /// Frosted clear refracting glass (default, matching `GlassInput` & `GlassSearch`).
    #[default]
    Frosted,
    /// Solid tinted glass surface.
    Tinted,
}

/// Builder for a frosted Liquid Glass text field wrapping `nsh_base::input()`.
pub struct GlassInput {
    value: Option<Reactive<String>>,
    default_value: String,
    placeholder: Option<Reactive<SharedString>>,
    size: GlassInputSize,
    clearable: bool,
    clear_label: SharedString,
    shake: bool,
    invalid: Reactive<bool>,
    shake_seq: Reactive<u64>,
    disabled: Reactive<bool>,
    readonly: Reactive<bool>,
    masked: Reactive<bool>,
    keyboard_type: KeyboardType,
    return_key_type: ReturnKeyType,
    start: Option<AnyElement>,
    end: Option<AnyElement>,
    material: GlassInputMaterial,
    accessibility_label: Option<Reactive<SharedString>>,
    on_change: Option<TextCallback>,
    on_submit: Option<TextCallback>,
    on_clear: Option<UnitCallback>,
    on_focus: Option<UnitCallback>,
    on_blur: Option<UnitCallback>,
}

/// Creates a new [`GlassInput`] builder.
pub fn glass_input() -> GlassInput {
    GlassInput {
        value: None,
        default_value: String::new(),
        placeholder: None,
        size: GlassInputSize::Md,
        clearable: true,
        clear_label: "Clear".into(),
        shake: true,
        invalid: Reactive::Static(false),
        shake_seq: Reactive::Static(0),
        disabled: Reactive::Static(false),
        readonly: Reactive::Static(false),
        masked: Reactive::Static(false),
        keyboard_type: KeyboardType::Default,
        return_key_type: ReturnKeyType::Default,
        start: None,
        end: None,
        material: GlassInputMaterial::Frosted,
        accessibility_label: None,
        on_change: None,
        on_submit: None,
        on_clear: None,
        on_focus: None,
        on_blur: None,
    }
}

impl GlassInput {
    /// Binds a controlled text value.
    pub fn value(mut self, value: impl IntoReactive<String>) -> Self {
        self.value = Some(value.into_reactive());
        self
    }

    /// Sets the initial text when uncontrolled.
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = value.into();
        self
    }

    /// Sets placeholder text displayed while empty.
    pub fn placeholder(mut self, placeholder: impl IntoReactive<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into_reactive());
        self
    }

    /// Sets the height and padding preset (`Sm`, `Md`, `Lg`).
    pub fn size(mut self, size: GlassInputSize) -> Self {
        self.size = size;
        self
    }

    /// Controls whether the budding clear droplet renders while non-empty (default `true`).
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Sets the accessibility label for the clear droplet button.
    pub fn clear_label(mut self, label: impl Into<SharedString>) -> Self {
        self.clear_label = label.into();
        self
    }

    /// Enables horizontal shake oscillation when `invalid` or `shake_seq` fires (default `true`).
    pub fn shake(mut self, shake: bool) -> Self {
        self.shake = shake;
        self
    }

    /// Marks the input invalid for accessibility and shakes on `false -> true`.
    pub fn invalid(mut self, invalid: impl IntoReactive<bool>) -> Self {
        self.invalid = invalid.into_reactive();
        self
    }

    /// Incrementing this counter triggers a fresh validation shake even if already invalid.
    pub fn shake_seq(mut self, seq: impl IntoReactive<u64>) -> Self {
        self.shake_seq = seq.into_reactive();
        self
    }

    /// Disables editing and the clear droplet.
    pub fn disabled(mut self, disabled: impl IntoReactive<bool>) -> Self {
        self.disabled = disabled.into_reactive();
        self
    }

    /// Makes the field read-only.
    pub fn readonly(mut self, readonly: impl IntoReactive<bool>) -> Self {
        self.readonly = readonly.into_reactive();
        self
    }

    /// Masks entered characters (passwords).
    pub fn masked(mut self, masked: impl IntoReactive<bool>) -> Self {
        self.masked = masked.into_reactive();
        self
    }

    /// Sets software keyboard layout.
    pub fn keyboard_type(mut self, kb: KeyboardType) -> Self {
        self.keyboard_type = kb;
        self
    }

    /// Sets return key label.
    pub fn return_key_type(mut self, ret: ReturnKeyType) -> Self {
        self.return_key_type = ret;
        self
    }

    /// Sets an optional leading element inside the glass pill (e.g. an icon or `https://`).
    pub fn start(mut self, el: impl IntoElement) -> Self {
        self.start = Some(el.into_element());
        self
    }

    /// Sets an optional trailing element inside the glass pill before the clear droplet.
    pub fn end(mut self, el: impl IntoElement) -> Self {
        self.end = Some(el.into_element());
        self
    }

    /// Sets the glass surface material (`Frosted` or `Tinted`).
    pub fn material(mut self, material: GlassInputMaterial) -> Self {
        self.material = material;
        self
    }

    /// Sets the screen-reader label on the underlying native text field.
    pub fn accessibility_label(mut self, label: impl IntoReactive<SharedString>) -> Self {
        self.accessibility_label = Some(label.into_reactive());
        self
    }

    /// Invoked whenever text changes (including clearing).
    pub fn on_change(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Invoked when Return/Enter submits the current text.
    pub fn on_submit(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_submit = Some(Rc::new(f));
        self
    }

    /// Invoked when the clear droplet button is pressed.
    pub fn on_clear(mut self, f: impl Fn() + 'static) -> Self {
        self.on_clear = Some(Rc::new(f));
        self
    }

    /// Invoked when the field gains keyboard focus.
    pub fn on_focus(mut self, f: impl Fn() + 'static) -> Self {
        self.on_focus = Some(Rc::new(f));
        self
    }

    /// Invoked when the field loses keyboard focus.
    pub fn on_blur(mut self, f: impl Fn() + 'static) -> Self {
        self.on_blur = Some(Rc::new(f));
        self
    }
}

impl IntoElement for GlassInput {
    fn into_element(self) -> AnyElement {
        render_input(self)
    }
}

fn render_input(mut cfg: GlassInput) -> AnyElement {
    let controlled = cfg.value.clone();
    let initial = controlled
        .as_ref()
        .map_or_else(|| cfg.default_value.clone(), |val| untracked(|| val.get()));
    let own = signal(initial);
    let current = {
        let controlled = controlled.clone();
        computed(move || controlled.as_ref().map_or_else(|| own.get(), Reactive::get))
    };

    let h = cfg.size.height();
    let pad_x = cfg.size.pad_x();
    let host_w = signal(288.0_f32);
    let shader_ready = signal(false);
    let input_ref = element_ref();
    let row_ref = element_ref();
    let ctrl = GlassLayerController::new(288.0, h, PAD_PT, INPUT_OPTICS.frost_cover);

    let clearable = cfg.clearable;
    let disabled = cfg.disabled.clone();
    let readonly = cfg.readonly.clone();
    let droplet_out = computed(move || {
        clearable && !current.get().is_empty() && !disabled.get() && !readonly.get()
    });

    let initially_out = untracked(|| droplet_out.get());
    let clear_opacity = animated_value(if initially_out { 0.7 } else { 0.0 });
    let clear_scale = animated_value(if initially_out { 1.0 } else { 0.4 });
    let shake_x = animated_value(0.0);

    setup_droplet_effect(
        ctrl,
        host_w,
        h,
        droplet_out,
        row_ref,
        clear_opacity,
        clear_scale,
    );
    setup_shake_effect(
        cfg.shake,
        cfg.invalid.clone(),
        cfg.shake_seq.clone(),
        shake_x,
    );

    let glass_cfg = GlassUnderlayConfig {
        material: match cfg.material {
            GlassInputMaterial::Frosted => GlassMaterial::Frosted,
            GlassInputMaterial::Tinted => GlassMaterial::Tinted,
        },
        optics: INPUT_OPTICS,
        pad: PAD_PT,
        render_scale: 1.0,
    };

    let start_slot = cfg.start.take();
    let end_slot = cfg.end.take();
    let clear_label = cfg.clear_label.clone();
    let on_change = cfg.on_change.clone();
    let on_clear = cfg.on_clear.clone();
    let click_disabled = cfg.disabled.clone();
    let material = cfg.material;
    let disabled_style = cfg.disabled.clone();

    let field_node = build_native_input(cfg, own, current, input_ref);
    let clear_button = build_clear_button(ClearButtonCtx {
        controlled,
        own,
        h,
        clear_label,
        droplet_out,
        clear_opacity,
        clear_scale,
        input_ref,
        on_change,
        on_clear,
    });

    wrap_input_shell(InputShellCtx {
        h,
        pad_x,
        material,
        host_w,
        shader_ready,
        input_ref,
        row_ref,
        ctrl,
        shake_x,
        disabled_style,
        click_disabled,
        droplet_out,
        glass_cfg,
        start_slot,
        field_node,
        end_slot,
        clear_button,
    })
}

struct InputShellCtx {
    h: f32,
    pad_x: f32,
    material: GlassInputMaterial,
    host_w: Signal<f32>,
    shader_ready: Signal<bool>,
    input_ref: ElementRef,
    row_ref: ElementRef,
    ctrl: GlassLayerController,
    shake_x: AnimatedValue,
    disabled_style: Reactive<bool>,
    click_disabled: Reactive<bool>,
    droplet_out: Memo<bool>,
    glass_cfg: GlassUnderlayConfig,
    start_slot: Option<AnyElement>,
    field_node: AnyElement,
    end_slot: Option<AnyElement>,
    clear_button: AnyElement,
}

fn wrap_input_shell(ctx: InputShellCtx) -> AnyElement {
    let InputShellCtx {
        h,
        pad_x,
        material,
        host_w,
        shader_ready,
        input_ref,
        row_ref,
        ctrl,
        shake_x,
        disabled_style,
        click_disabled,
        droplet_out,
        glass_cfg,
        start_slot,
        field_node,
        end_slot,
        clear_button,
    } = ctx;
    let spacer_w = (h * APART_FACTOR - pad_x * 0.5).max(0.0);

    view()
        .relative()
        .w_full()
        .h(px(h))
        .rounded_full()
        .bind_translate_x(&shake_x)
        .style_with(move |s| {
            let s = if disabled_style.get() {
                s.opacity(0.4)
            } else {
                s
            };
            let s = s.bg(fallback_surface(material, shader_ready.get()));
            if shader_ready.get() {
                s
            } else {
                s.border_1()
                    .border_color(fallback_border_color(shader_ready.get()))
            }
        })
        .on_layout(move |bounds: &Bounds<Points>| {
            let w = bounds.size.width.0.max(1.0);
            if (host_w.get_untracked() - w).abs() > 0.25 {
                host_w.set(w);
            }
            ctrl.sync_layout(bounds);
        })
        .on_mouse_move(move |e: &MouseEvent| ctrl.on_mouse_move(e.position))
        .on_mouse_leave(move |_: &MouseEvent| animate_spring(&ctrl.light_mix, 0.0, LIGHT_FADE))
        .on_touch(move |e: &TouchEvent| match e.phase {
            TouchPhase::Start => {
                if let Some(pt) = e.points.first() {
                    aim_surface_light(ctrl, pt.location, host_w.get_untracked(), h);
                }
            }
            TouchPhase::Move => {}
            TouchPhase::End | TouchPhase::Cancel => {
                animate_spring(&ctrl.light_amount, 0.0, LIGHT_FADE);
            }
        })
        .on_press(move |_: &PressEvent| {
            if !untracked(|| click_disabled.get()) {
                input_ref.focus();
            }
        })
        .child(glass_underlay(
            ctrl,
            glass_cfg,
            move || surface_rgb(dark()),
            move || background_rgb(dark()),
            shader_ready,
        ))
        .child(build_input_row(
            row_ref,
            pad_x,
            spacer_w,
            droplet_out,
            start_slot,
            field_node,
            end_slot,
        ))
        .child(clear_button)
        .into_element()
}

fn build_input_row(
    row_ref: ElementRef,
    pad_x: f32,
    spacer_w: f32,
    droplet_out: Memo<bool>,
    start_slot: Option<AnyElement>,
    field_node: AnyElement,
    end_slot: Option<AnyElement>,
) -> AnyElement {
    view()
        .element_ref(&row_ref)
        .w_full()
        .h_full()
        .px(px(pad_x))
        .flex_row()
        .items_center()
        .gap_2()
        .when_some(start_slot, |parent, el| {
            parent.child(
                view()
                    .flex_shrink_0()
                    .opacity(0.6)
                    .text_color(foreground)
                    .accessibility_elements_hidden(true)
                    .child(el),
            )
        })
        .child(field_node)
        .when_some(end_slot, |parent, el| {
            parent.child(
                view()
                    .flex_shrink_0()
                    .opacity(0.6)
                    .text_color(foreground)
                    .accessibility_elements_hidden(true)
                    .child(el),
            )
        })
        .child(when(
            move || droplet_out.get(),
            move || {
                view()
                    .w(px(spacer_w))
                    .h_full()
                    .flex_shrink_0()
                    .pointer_events(PointerEvents::None)
            },
        ))
        .into_element()
}

fn setup_droplet_effect(
    ctrl: GlassLayerController,
    host_w: Signal<f32>,
    h: f32,
    droplet_out: Memo<bool>,
    row_ref: ElementRef,
    clear_opacity: AnimatedValue,
    clear_scale: AnimatedValue,
) {
    let was_out = stored(untracked(|| droplet_out.get()));
    effect(move || {
        let out = droplet_out.get();
        let w = host_w.get();
        if was_out.replace(out) != out && !reduce_motion() {
            row_ref.animate_layout(LayoutTransition::new(
                LayoutCurve::bezier(0.2, 0.8, 0.2, 1.0),
                260.0,
            ));
        }
        apply_droplet_physics(ctrl, out, w, h, clear_opacity, clear_scale);
    });
}

fn setup_shake_effect(
    shake_enabled: bool,
    invalid: Reactive<bool>,
    shake_seq: Reactive<u64>,
    shake_x: AnimatedValue,
) {
    let prev_invalid = stored(untracked(|| invalid.get()));
    let prev_seq = stored(untracked(|| shake_seq.get()));
    effect(move || {
        let inv = invalid.get();
        let seq = shake_seq.get();
        let became_invalid = inv && !prev_invalid.replace(inv);
        let seq_bumped = seq != prev_seq.replace(seq);
        if shake_enabled && (became_invalid || seq_bumped) {
            trigger_shake(&shake_x);
        }
    });
}

fn build_native_input(
    cfg: GlassInput,
    own: Signal<String>,
    current: Memo<String>,
    input_ref: ElementRef,
) -> AnyElement {
    let is_controlled = cfg.value.is_some();
    let placeholder = cfg.placeholder;
    let invalid = cfg.invalid;
    let on_change = cfg.on_change;
    let on_submit = cfg.on_submit;
    let on_focus = cfg.on_focus;
    let on_blur = cfg.on_blur;

    let node = input()
        .element_ref(&input_ref)
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .text_size(px(cfg.size.text_pt()))
        .font_weight(FontWeight::MEDIUM)
        .text_color(foreground)
        .placeholder_color(move || color(muted_foreground()))
        .caret_color(move || color(brand()))
        .selection_color(move || color(brand()).opacity(0.25))
        .value(current)
        .default_value(cfg.default_value)
        .disabled(cfg.disabled)
        .readonly(cfg.readonly)
        .masked(cfg.masked)
        .keyboard_type(cfg.keyboard_type)
        .return_key_type(cfg.return_key_type)
        .accessibility_state(move || AccessibilityState {
            invalid: invalid.get(),
            ..AccessibilityState::default()
        })
        .on_change(move |next: &str| {
            if !is_controlled {
                own.set(next.to_owned());
            }
            if let Some(cb) = &on_change {
                cb(next.to_owned());
            }
        })
        .on_submit(move |val: &str| {
            if let Some(cb) = &on_submit {
                cb(val.to_owned());
            }
        })
        .on_focus(move || {
            if let Some(cb) = &on_focus {
                cb();
            }
        })
        .on_blur(move || {
            if let Some(cb) = &on_blur {
                cb();
            }
        });

    let node = match placeholder {
        Some(ph) => node.placeholder(computed(move || ph.get().to_string())),
        None => node,
    };
    let acc_label = cfg.accessibility_label;
    let node = node.optional_label(computed(move || acc_label.as_ref().map(Reactive::get)));
    node.into_element()
}

struct ClearButtonCtx {
    controlled: Option<Reactive<String>>,
    own: Signal<String>,
    h: f32,
    clear_label: SharedString,
    droplet_out: Memo<bool>,
    clear_opacity: AnimatedValue,
    clear_scale: AnimatedValue,
    input_ref: ElementRef,
    on_change: Option<TextCallback>,
    on_clear: Option<UnitCallback>,
}

fn build_clear_button(ctx: ClearButtonCtx) -> AnyElement {
    let ClearButtonCtx {
        controlled,
        own,
        h,
        clear_label,
        droplet_out,
        clear_opacity,
        clear_scale,
        input_ref,
        on_change,
        on_clear,
    } = ctx;
    let is_controlled = controlled.is_some();

    view()
        .absolute()
        .top(px(0.0))
        .right(px(0.0))
        .w(px(h))
        .h(px(h))
        .rounded_full()
        .items_center()
        .justify_center()
        .cursor(Cursor::Pointer)
        .role(AccessibilityRole::Button)
        .label(clear_label)
        .accessibility_elements_hidden(move || !droplet_out.get())
        .style_with(move |s| {
            if droplet_out.get() {
                s
            } else {
                s.pointer_events(PointerEvents::None)
            }
        })
        .on_press(move |_: &PressEvent| {
            if !droplet_out.get_untracked() {
                return;
            }
            if !is_controlled {
                own.set(String::new());
            }
            if let Some(cb) = &on_clear {
                cb();
            }
            if let Some(cb) = &on_change {
                cb(String::new());
            }
            input_ref.focus();
        })
        .child(
            view()
                .bind_opacity(&clear_opacity)
                .bind_scale(&clear_scale)
                .child(icon(IconName::X, 14.0).text_color(foreground)),
        )
        .into_element()
}

/// Builder for a rising validation error pill (`INPUT_ERROR`) placed below a [`GlassInput`].
pub struct GlassInputError {
    message: Reactive<SharedString>,
    shown: Reactive<bool>,
    trigger_seq: Reactive<u64>,
    hide_after_ms: u64,
    on_shown_change: Option<ShownCallback>,
}

/// Creates a new [`GlassInputError`] pill displaying `message`.
pub fn glass_input_error(message: impl IntoReactive<SharedString>) -> GlassInputError {
    GlassInputError {
        message: message.into_reactive(),
        shown: Reactive::Static(false),
        trigger_seq: Reactive::Static(0),
        hide_after_ms: 2000,
        on_shown_change: None,
    }
}

impl GlassInputError {
    /// Controls visibility of the error pill.
    pub fn shown(mut self, shown: impl IntoReactive<bool>) -> Self {
        self.shown = shown.into_reactive();
        self
    }

    /// Incrementing this counter re-presents the error pill even if already shown.
    pub fn trigger_seq(mut self, seq: impl IntoReactive<u64>) -> Self {
        self.trigger_seq = seq.into_reactive();
        self
    }

    /// Auto-hide delay in milliseconds (`0` keeps the pill visible while `shown` is true).
    pub fn hide_after_ms(mut self, ms: u64) -> Self {
        self.hide_after_ms = ms;
        self
    }

    /// Invoked when the error pill begins entering (`true`) or finishes exiting (`false`).
    pub fn on_shown_change(mut self, f: impl Fn(bool) + 'static) -> Self {
        self.on_shown_change = Some(Rc::new(f));
        self
    }
}

impl IntoElement for GlassInputError {
    fn into_element(self) -> AnyElement {
        render_input_error(self)
    }
}

fn render_input_error(cfg: GlassInputError) -> AnyElement {
    let initially_shown = untracked(|| cfg.shown.get());
    let pill_visible = signal(initially_shown);
    let pill_y = animated_value(if initially_shown { 0.0 } else { 20.0 });
    let pill_scale = animated_value(if initially_shown { 1.0 } else { 0.9 });
    let pill_opacity = animated_value(if initially_shown { 1.0 } else { 0.0 });

    let hide_gen = stored(0_u64);
    let prev_shown = stored(initially_shown);
    let prev_seq = stored(untracked(|| cfg.trigger_seq.get()));
    let told_shown = stored(initially_shown);
    let on_shown_change = cfg.on_shown_change.clone();

    let notify_shown: ShownCallback = Rc::new(move |next: bool| {
        if told_shown.replace(next) != next
            && let Some(cb) = &on_shown_change
        {
            cb(next);
        }
    });

    let shown_sig = cfg.shown;
    let trigger_sig = cfg.trigger_seq;
    let hide_ms = cfg.hide_after_ms;
    effect(move || {
        let should_show = shown_sig.get();
        let seq = trigger_sig.get();
        let was_shown = prev_shown.replace(should_show);
        let seq_bumped = seq != prev_seq.replace(seq);

        if should_show && (!was_shown || seq_bumped) {
            let hide_id = hide_gen.get().wrapping_add(1);
            hide_gen.replace(hide_id);
            pill_visible.set(true);
            notify_shown(true);
            animate_pill_enter(pill_y, pill_scale, pill_opacity);
            if hide_ms > 0 {
                let notify_timeout = Rc::clone(&notify_shown);
                drop(set_timeout(Duration::from_millis(hide_ms), move || {
                    if hide_gen.get() == hide_id {
                        animate_pill_exit(
                            pill_y,
                            pill_scale,
                            pill_opacity,
                            pill_visible,
                            hide_gen,
                            hide_id,
                        );
                        notify_timeout(false);
                    }
                }));
            }
        } else if !should_show && was_shown {
            let hide_id = hide_gen.get().wrapping_add(1);
            hide_gen.replace(hide_id);
            animate_pill_exit(
                pill_y,
                pill_scale,
                pill_opacity,
                pill_visible,
                hide_gen,
                hide_id,
            );
            notify_shown(false);
        }
    });

    let message = cfg.message;
    view()
        .relative()
        .w_full()
        .items_center()
        .style_with(move |s| {
            if pill_visible.get() {
                s.pt(px(8.0))
            } else {
                s.h(px(0.0))
            }
        })
        .child(when(
            move || pill_visible.get(),
            move || {
                let message = message.clone();
                view()
                    .px(px(14.0))
                    .py(px(6.0))
                    .rounded_full()
                    .bg(error_pill_bg)
                    .pointer_events(PointerEvents::None)
                    .bind_translate_y(&pill_y)
                    .bind_scale(&pill_scale)
                    .bind_opacity(&pill_opacity)
                    .child(
                        text(move || message.get())
                            .text_size(px(13.0))
                            .line_height(px(18.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(error_pill_fg),
                    )
            },
        ))
        .into_element()
}

/// Validation failure reason returned by [`validate_email`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmailValidationError {
    /// Input was empty or contained only whitespace.
    Missing,
    /// Input failed basic `local@domain.tld` structural checks.
    Mismatch,
}

/// Validates an email address string without panicking on arbitrary Unicode or control characters.
pub fn validate_email(raw: &str) -> Result<(), EmailValidationError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(EmailValidationError::Missing);
    }
    let Some((local, domain)) = trimmed.split_once('@') else {
        return Err(EmailValidationError::Mismatch);
    };
    let valid = !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && !trimmed.contains(char::is_whitespace)
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.');
    if valid {
        Ok(())
    } else {
        Err(EmailValidationError::Mismatch)
    }
}

/// Smoothly animates an adjacent control's vertical follow offset when an error pill appears.
pub fn animate_follow_offset(offset: &AnimatedValue, shown: bool) {
    let target = if shown { FOLLOW_OFFSET_PT } else { 0.0 };
    animate_timing(offset, target, 250.0, Easing::Bezier(0.2, 0.8, 0.2, 1.0));
}

fn apply_droplet_physics(
    ctrl: GlassLayerController,
    out: bool,
    host_w: f32,
    h: f32,
    clear_opacity: AnimatedValue,
    clear_scale: AnimatedValue,
) {
    let unit = (h / 120.0).max(0.05);
    let reserve_pt = APART_FACTOR * h;
    let body_spec = BUD_BODY;
    let drop_spec = if out { BUD_OUT } else { BUD_IN };

    let target_hx = if out {
        ((host_w - reserve_pt) * 0.5).max(h * 0.5)
    } else {
        host_w * 0.5
    };
    let target_body_x = if out { -(reserve_pt * 0.5) / unit } else { 0.0 };
    let target_drop_x = (host_w * 0.5 - h * 0.5) / unit;

    animate_spring(&ctrl.hx, target_hx, body_spec);
    animate_spring(&ctrl.body_x, target_body_x, body_spec);
    ctrl.drop_x.set(target_drop_x);
    animate_spring(&ctrl.drop_r, if out { 58.0 } else { 0.0 }, drop_spec);
    animate_spring(&ctrl.drop_k, if out { 28.0 } else { 0.0 }, drop_spec);

    if out {
        animate_timing(
            &clear_opacity,
            0.7,
            260.0,
            Easing::Bezier(0.2, 0.8, 0.2, 1.0),
        );
        animate_timing(&clear_scale, 1.0, 260.0, Easing::Bezier(0.2, 0.8, 0.2, 1.0));
    } else {
        animate_timing(
            &clear_opacity,
            0.0,
            150.0,
            Easing::Bezier(0.2, 0.8, 0.2, 1.0),
        );
        animate_timing(&clear_scale, 0.4, 150.0, Easing::Bezier(0.2, 0.8, 0.2, 1.0));
    }
}

fn trigger_shake(shake_x: &AnimatedValue) {
    if reduce_motion() {
        shake_x.set(0.0);
        return;
    }
    let frames = [0.0_f32, -2.0, 2.0, -2.0, 2.0, 0.0]
        .into_iter()
        .map(Keyframe::new);
    let timing = KeyframeTiming::new(200.0).easing(Easing::EaseIn);
    drop(Animation::keyframes(shake_x, frames, timing).start());
}

fn animate_pill_enter(y: AnimatedValue, scale: AnimatedValue, opacity: AnimatedValue) {
    if reduce_motion() {
        y.set(0.0);
        scale.set(1.0);
        opacity.set(1.0);
        return;
    }
    y.set(8.0);
    scale.set(0.94);
    opacity.set(0.0);
    drop(request_animation_frame(move |_| {
        let omega = std::f32::consts::TAU / (0.2 * 1.2);
        let spring = spring_omega_zeta(omega, 0.8);
        animate_raw_spring(&y, 0.0, spring);
        animate_raw_spring(&scale, 1.0, spring);
        animate_timing(&opacity, 1.0, 180.0, Easing::EaseOut);
    }));
}

fn animate_pill_exit(
    y: AnimatedValue,
    scale: AnimatedValue,
    opacity: AnimatedValue,
    pill_visible: Signal<bool>,
    hide_gen: Stored<u64>,
    hide_id: u64,
) {
    if reduce_motion() {
        pill_visible.set(false);
        return;
    }
    animate_timing(&y, -20.0, 300.0, Easing::EaseOut);
    animate_timing(&scale, 1.4, 300.0, Easing::EaseOut);
    animate_timing(&opacity, 0.0, 300.0, Easing::EaseOut);
    drop(set_timeout(Duration::from_millis(310), move || {
        if hide_gen.get() == hide_id {
            pill_visible.set(false);
        }
    }));
}

fn aim_surface_light(ctrl: GlassLayerController, pos: Point<Points>, w: f32, h: f32) {
    let unit = (h / 120.0).max(0.05);
    let rx = (pos.x.0 - w * 0.5) / unit;
    let ry = (pos.y.0 - h * 0.5) / unit;
    let span = (0.9 * w.max(h)).clamp(36.0, 180.0) / unit;
    ctrl.light_x.set(rx);
    ctrl.light_y.set(ry);
    ctrl.light_r.set(span);
    let strength = if dark() { 0.16 } else { 0.30 };
    animate_spring(&ctrl.light_amount, strength, LIGHT_RISE);
}

fn fallback_surface(material: GlassInputMaterial, shader_ready: bool) -> AdaptiveColor {
    if shader_ready {
        return AdaptiveColor::from(transparent_black());
    }
    match material {
        GlassInputMaterial::Frosted => AdaptiveColor::new(rgba(0xffffffb3), rgba(0x171717b3)),
        GlassInputMaterial::Tinted => AdaptiveColor::new(rgba(0xf3f3f5ff), rgba(0x1c1c1eff)),
    }
}

fn fallback_border_color(shader_ready: bool) -> AdaptiveColor {
    if shader_ready {
        AdaptiveColor::from(transparent_black())
    } else {
        AdaptiveColor::new(rgba(0x0000001a), rgba(0xffffff26))
    }
}

fn error_pill_bg() -> AdaptiveColor {
    AdaptiveColor::new(rgba(0xd93045f2), rgba(0xe5485df2))
}

fn error_pill_fg() -> AdaptiveColor {
    AdaptiveColor::new(white(), white())
}
