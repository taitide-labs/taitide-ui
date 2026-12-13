//! Liquid Glass checkbox wrapping `nsh_base::checkbox()` with `control_lens.wgsl`.

use std::rc::Rc;

use nsh_base::checkbox;
use nsh_core::{TouchEvent, TouchPhase, prelude::*};

use crate::icons::{IconName, icon};
use crate::motion::{PRESS, SpringSpec, animate_spring};
use crate::tokens::{brand, foreground, muted_foreground, text_caption, text_ui};
use crate::ui::control_lens::{ControlLensController, ControlLensOptics, control_lens_underlay};

#[cfg(test)]
mod tests;

const BOX_DU: f32 = 100.0;
const CAP_SCALE: f32 = 1.2;
const SWELL_SCALE: f32 = 1.18;
const REST_BEND: f32 = 0.55;
const PAD_PT: f32 = 18.0;
const FILL_SPRING: SpringSpec = SpringSpec {
    omega: 18.0,
    zeta: 1.0,
};

/// Corner geometry for [`GlassCheckbox`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum CheckboxShape {
    /// Rounded square (`30%` corner radius, default).
    #[default]
    Rounded,
    /// Full circle (`50%` corner radius).
    Circle,
}

/// Box dimensions presets matching `Checkbox.tsx` (`sm | md | lg`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum GlassCheckboxSize {
    /// `18pt` box.
    Sm,
    /// `22pt` box (default).
    #[default]
    Md,
    /// `28pt` box.
    Lg,
}

impl GlassCheckboxSize {
    const fn box_size(self) -> f32 {
        match self {
            Self::Sm => 18.0,
            Self::Md => 22.0,
            Self::Lg => 28.0,
        }
    }

    const fn unit(self) -> f32 {
        self.box_size() / BOX_DU
    }
}

/// Builder for [`GlassCheckbox`], a Liquid Glass checkbox wrapping `nsh_base::checkbox()`.
pub struct GlassCheckbox {
    checked: Option<Reactive<bool>>,
    default_checked: bool,
    indeterminate: Reactive<bool>,
    disabled: Reactive<bool>,
    label: Option<Reactive<SharedString>>,
    description: Option<Reactive<SharedString>>,
    color: Option<Reactive<AdaptiveColor>>,
    shape: CheckboxShape,
    size: GlassCheckboxSize,
    accessibility_label: Option<Reactive<SharedString>>,
    on_change: Option<Rc<dyn Fn(bool)>>,
}

/// Creates a new [`GlassCheckbox`] builder.
pub fn glass_checkbox() -> GlassCheckbox {
    GlassCheckbox {
        checked: None,
        default_checked: false,
        indeterminate: Reactive::Static(false),
        disabled: Reactive::Static(false),
        label: None,
        description: None,
        color: None,
        shape: CheckboxShape::Rounded,
        size: GlassCheckboxSize::Md,
        accessibility_label: None,
        on_change: None,
    }
}

impl GlassCheckbox {
    /// Binds a controlled checked state.
    pub fn checked(mut self, checked: impl IntoReactive<bool>) -> Self {
        self.checked = Some(checked.into_reactive());
        self
    }

    /// Sets initial checked state when uncontrolled (default `false`).
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    /// Displays an indeterminate dash instead of a checkmark.
    pub fn indeterminate(mut self, indeterminate: impl IntoReactive<bool>) -> Self {
        self.indeterminate = indeterminate.into_reactive();
        self
    }

    /// Disables presses and keyboard activation.
    pub fn disabled(mut self, disabled: impl IntoReactive<bool>) -> Self {
        self.disabled = disabled.into_reactive();
        self
    }

    /// Sets primary label beside the checkbox.
    pub fn label(mut self, label: impl IntoReactive<SharedString>) -> Self {
        self.label = Some(label.into_reactive());
        self
    }

    /// Sets secondary descriptive line beneath `label`.
    pub fn description(mut self, description: impl IntoReactive<SharedString>) -> Self {
        self.description = Some(description.into_reactive());
        self
    }

    /// Sets custom fill color when checked (defaults to kit brand blue).
    pub fn color(mut self, color: impl IntoReactive<AdaptiveColor>) -> Self {
        self.color = Some(color.into_reactive());
        self
    }

    /// Sets rounded square or circle shape.
    pub fn shape(mut self, shape: CheckboxShape) -> Self {
        self.shape = shape;
        self
    }

    /// Sets box size preset.
    pub fn size(mut self, size: GlassCheckboxSize) -> Self {
        self.size = size;
        self
    }

    /// Sets accessible label when `label` is omitted.
    pub fn accessibility_label(mut self, label: impl IntoReactive<SharedString>) -> Self {
        self.accessibility_label = Some(label.into_reactive());
        self
    }

    /// Registers callback invoked when toggled via click, Space, or Return.
    pub fn on_change(mut self, f: impl Fn(bool) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl IntoElement for GlassCheckbox {
    fn into_element(self) -> AnyElement {
        render_checkbox(self)
    }
}

struct IndicatorConfig {
    color: Option<Reactive<AdaptiveColor>>,
    indeterminate: Reactive<bool>,
    box_pt: f32,
    radius_pt: f32,
    fill_anim: AnimatedValue,
    mark_scale: AnimatedValue,
    ctrl: ControlLensController,
    optics: ControlLensOptics,
    shader_ready: Signal<bool>,
}

fn render_checkbox(mut cfg: GlassCheckbox) -> AnyElement {
    let initial = cfg
        .checked
        .as_ref()
        .map(|r| untracked(|| r.get()))
        .unwrap_or(cfg.default_checked);
    let initial_indet = untracked(|| cfg.indeterminate.get());
    let own = signal(initial);
    let checked_rx = cfg.checked.clone();
    let is_controlled = checked_rx.is_some();
    let current = computed(move || {
        checked_rx
            .as_ref()
            .map(Reactive::get)
            .unwrap_or_else(|| own.get())
    });

    let box_pt = cfg.size.box_size();
    let unit = cfg.size.unit();
    let radius_du = match cfg.shape {
        CheckboxShape::Rounded => 30.0,
        CheckboxShape::Circle => BOX_DU * 0.5,
    };
    let radius_pt = (radius_du / BOX_DU) * box_pt;

    let cap_du = BOX_DU * CAP_SCALE;
    let optics = ControlLensOptics {
        unit,
        rest_height: cap_du,
        corner_radius: radius_du * CAP_SCALE * SWELL_SCALE,
        rest_refraction: ControlLensOptics::CHECKBOX.refraction * REST_BEND,
        frost_at_rest: 0.0,
        ..ControlLensOptics::CHECKBOX
    };

    let rest_half = (cap_du * 0.5, cap_du * 0.5);
    let lens_half = (rest_half.0 * SWELL_SCALE, rest_half.1 * SWELL_SCALE);
    let center_du = PAD_PT / unit + BOX_DU * 0.5;
    let ctrl = ControlLensController::new(center_du, center_du, rest_half.0, rest_half.1);

    let fill_anim = animated_value(if initial || initial_indet { 1.0 } else { 0.0 });
    let mark_scale = animated_value(if initial || initial_indet { 1.0 } else { 0.65 });
    let shader_ready = signal(false);

    let indet_eff = cfg.indeterminate.clone();
    effect(move || {
        let active = current.get() || indet_eff.get();
        animate_spring(&fill_anim, if active { 1.0 } else { 0.0 }, FILL_SPRING);
        animate_spring(&mark_scale, if active { 1.0 } else { 0.65 }, PRESS);
    });

    let indicator_view = build_indicator(IndicatorConfig {
        color: cfg.color.take(),
        indeterminate: cfg.indeterminate.clone(),
        box_pt,
        radius_pt,
        fill_anim,
        mark_scale,
        ctrl,
        optics,
        shader_ready,
    });

    let disabled_hover = cfg.disabled.clone();
    let disabled_touch = cfg.disabled.clone();
    let disabled_opacity = cfg.disabled.clone();
    let control = build_checkbox_control(
        cfg,
        own,
        is_controlled,
        current,
        box_pt,
        radius_pt,
        indicator_view,
    );

    attach_checkbox_gestures(
        control,
        disabled_hover,
        disabled_touch,
        disabled_opacity,
        ctrl,
        rest_half,
        lens_half,
    )
}

fn attach_checkbox_gestures(
    control: AnyElement,
    disabled_hover: Reactive<bool>,
    disabled_touch: Reactive<bool>,
    disabled_opacity: Reactive<bool>,
    ctrl: ControlLensController,
    rest_half: (f32, f32),
    lens_half: (f32, f32),
) -> AnyElement {
    view()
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
        .on_mouse_leave(move |_: &MouseEvent| {
            ctrl.set_hovered(false);
            ctrl.set_pressed(false, dark(), rest_half, lens_half);
        })
        .on_touch(move |e: &TouchEvent| {
            if untracked(|| disabled_touch.get()) {
                return;
            }
            match e.phase {
                TouchPhase::Start => ctrl.set_pressed(true, dark(), rest_half, lens_half),
                TouchPhase::Move => {}
                TouchPhase::End | TouchPhase::Cancel => {
                    ctrl.set_pressed(false, dark(), rest_half, lens_half);
                }
            }
        })
        .child(control)
        .into_element()
}

fn build_checkbox_control(
    cfg: GlassCheckbox,
    own: Signal<bool>,
    is_controlled: bool,
    current: Memo<bool>,
    box_pt: f32,
    radius_pt: f32,
    indicator_view: AnyElement,
) -> AnyElement {
    let has_labels = cfg.label.is_some() || cfg.description.is_some();
    let a11y_label = cfg.accessibility_label.or_else(|| cfg.label.clone());
    let on_change = cfg.on_change;

    checkbox()
        .checked(current)
        .indeterminate(cfg.indeterminate)
        .disabled(cfg.disabled)
        .accessibility_label(computed(move || a11y_label.as_ref().map(Reactive::get)))
        .flex_row()
        .items_start()
        .gap_3()
        .indicator_style(move |s| {
            s.relative()
                .w(px(box_pt))
                .h(px(box_pt))
                .rounded(px(radius_pt))
                .flex_shrink_0()
                .cursor(Cursor::Pointer)
        })
        .indicator(indicator_view)
        .on_change(move |next: &bool| {
            if !is_controlled {
                own.set(*next);
            }
            if let Some(cb) = &on_change {
                cb(*next);
            }
        })
        .when(has_labels, |c| {
            c.child(render_label_block(cfg.label, cfg.description, box_pt))
        })
        .into_element()
}

fn build_indicator(cfg: IndicatorConfig) -> AnyElement {
    let IndicatorConfig {
        color,
        indeterminate,
        box_pt,
        radius_pt,
        fill_anim,
        mark_scale,
        ctrl,
        optics,
        shader_ready,
    } = cfg;
    let icon_size = (box_pt * 0.62).max(12.0);
    let indet_dash = indeterminate.clone();
    let indet_check = indeterminate;

    view()
        .relative()
        .w(px(box_pt))
        .h(px(box_pt))
        .rounded(px(radius_pt))
        .bg(well_color)
        .items_center()
        .justify_center()
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .right(px(0.0))
                .bottom(px(0.0))
                .left(px(0.0))
                .rounded(px(radius_pt))
                .bg(move || color.as_ref().map(Reactive::get).unwrap_or_else(brand))
                .bind_opacity(&fill_anim)
                .items_center()
                .justify_center()
                .child(
                    view()
                        .bind_scale(&mark_scale)
                        .bind_opacity(&fill_anim)
                        .child(when(
                            move || indet_dash.get(),
                            move || icon(IconName::Minus, icon_size).text_color(white()),
                        ))
                        .child(when(
                            move || !indet_check.get(),
                            move || icon(IconName::Check, icon_size).text_color(white()),
                        )),
                ),
        )
        .child(control_lens_underlay(ctrl, optics, PAD_PT, shader_ready))
        .into_element()
}

fn render_label_block(
    label: Option<Reactive<SharedString>>,
    description: Option<Reactive<SharedString>>,
    box_pt: f32,
) -> AnyElement {
    let has_label = label.is_some();
    let has_desc = description.is_some();
    view()
        .min_h(px(box_pt))
        .justify_center()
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

fn well_color() -> AdaptiveColor {
    AdaptiveColor::new(rgba(0x78788024), rgba(0x78788047))
}
