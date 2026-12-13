//! Liquid Glass `GlassButton` surface with hover wobble, press swell, pointer light/glow,
//! directional rim lean, and rubber-band gel pull.

#[cfg(test)]
mod tests;

use std::rc::Rc;

use nsh_base::button;
use nsh_core::prelude::*;

use crate::icons::{IconName, icon};
use crate::motion::{PULL_RELEASE, animate_spring};
use crate::tokens::{
    BORDER_HAIRLINE, RADIUS_PILL, foreground, primary, primary_foreground, ring, stage_rgb,
    surface_rgb,
};
use crate::ui::glass_layer::{
    GlassLayerController, GlassMaterial, GlassOptics, GlassSize, GlassUnderlayConfig,
    glass_underlay,
};

const PAD_PT: f32 = 28.0;
const PULL_INPUT: [f32; 5] = [-120.0, -32.0, 0.0, 32.0, 120.0];
const PULL_OUTPUT: [f32; 5] = [-14.0, -7.5, 0.0, 7.5, 14.0];

/// Leading or trailing icon placement inside [`GlassButton`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconPosition {
    /// Icon placed before the label.
    Start,
    /// Icon placed after the label (`glass-button.tsx` default).
    #[default]
    End,
}

#[derive(Clone, Copy)]
struct SizeMetrics {
    height: f32,
    pad_x: f32,
    gap: f32,
    font: f32,
    icon: f32,
}

fn size_metrics(size: GlassSize) -> SizeMetrics {
    match size {
        GlassSize::Sm => SizeMetrics {
            height: size.height_pt(),
            pad_x: 16.0,
            gap: 6.0,
            font: 13.0,
            icon: 14.0,
        },
        GlassSize::Md => SizeMetrics {
            height: size.height_pt(),
            pad_x: 20.0,
            gap: 8.0,
            font: 14.0,
            icon: 16.0,
        },
        GlassSize::Lg => SizeMetrics {
            height: size.height_pt(),
            pad_x: 24.0,
            gap: 8.0,
            font: 15.0,
            icon: 18.0,
        },
        GlassSize::Xl => SizeMetrics {
            height: size.height_pt(),
            pad_x: 32.0,
            gap: 10.0,
            font: 18.0,
            icon: 20.0,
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

fn default_optics(material: GlassMaterial, tint: Option<f32>) -> (GlassOptics, f32) {
    let mut optics = match material {
        GlassMaterial::Clear => GlassOptics::CLEAR,
        GlassMaterial::Tinted => GlassOptics::TINTED,
        GlassMaterial::Frosted => GlassOptics::FROSTED,
    };
    let frost = match (material, tint) {
        (GlassMaterial::Tinted, _) => 1.0,
        (_, Some(t)) => t.clamp(0.0, 1.0),
        (GlassMaterial::Clear, None) => optics.frost_cover,
        (GlassMaterial::Frosted, None) => optics.frost_cover,
    };
    optics.frost_cover = frost;
    (optics, frost)
}

fn resolve_tint_rgb(material: GlassMaterial, custom: Option<[f32; 3]>, is_dark: bool) -> [f32; 3] {
    if let Some(rgb) = custom {
        return rgb;
    }
    match material {
        GlassMaterial::Clear | GlassMaterial::Frosted => surface_rgb(is_dark),
        GlassMaterial::Tinted => {
            if is_dark {
                [0.957, 0.957, 0.961]
            } else {
                [0.043, 0.043, 0.047]
            }
        }
    }
}

fn fallback_bg(material: GlassMaterial, custom_tint: Option<[f32; 3]>) -> AdaptiveColor {
    match material {
        GlassMaterial::Clear => AdaptiveColor::new(
            rgb_to_hsla([1.0, 1.0, 1.0], 0.65),
            rgb_to_hsla([1.0, 1.0, 1.0], 0.12),
        ),
        GlassMaterial::Frosted => AdaptiveColor::new(
            rgb_to_hsla([1.0, 1.0, 1.0], 0.80),
            rgb_to_hsla([0.16, 0.16, 0.18], 0.68),
        ),
        GlassMaterial::Tinted => match custom_tint {
            Some(rgb) => AdaptiveColor::new(rgb_to_hsla(rgb, 1.0), rgb_to_hsla(rgb, 1.0)),
            None => primary(),
        },
    }
}

fn fallback_border(material: GlassMaterial) -> AdaptiveColor {
    match material {
        GlassMaterial::Clear | GlassMaterial::Frosted => AdaptiveColor::new(
            rgb_to_hsla([0.0, 0.0, 0.0], 0.10),
            rgb_to_hsla([1.0, 1.0, 1.0], 0.16),
        ),
        GlassMaterial::Tinted => AdaptiveColor::new(transparent_black(), transparent_black()),
    }
}

fn default_ink(material: GlassMaterial, custom_tint: Option<[f32; 3]>) -> AdaptiveColor {
    match material {
        GlassMaterial::Clear | GlassMaterial::Frosted => foreground(),
        GlassMaterial::Tinted => match custom_tint {
            Some(_) => AdaptiveColor::new(white(), white()),
            None => primary_foreground(),
        },
    }
}

/// Interactive Liquid Glass pill button supporting Clear, Tinted, and Frosted materials.
pub struct GlassButton {
    label: Rc<dyn Fn() -> SharedString>,
    material: GlassMaterial,
    size: GlassSize,
    icon: Option<IconName>,
    icon_position: IconPosition,
    tint: Option<f32>,
    tint_rgb: Option<[f32; 3]>,
    text_color: Option<AdaptiveColor>,
    pull: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    test_id: Option<&'static str>,
    on_press: Option<Rc<dyn Fn()>>,
}

impl GlassButton {
    /// Creates a clear Liquid Glass pill button with a static label.
    pub fn new(label: impl Into<SharedString>) -> Self {
        let owned: SharedString = label.into();
        Self {
            label: Rc::new(move || owned.clone()),
            material: GlassMaterial::Clear,
            size: GlassSize::Md,
            icon: None,
            icon_position: IconPosition::End,
            tint: None,
            tint_rgb: None,
            text_color: None,
            pull: true,
            disabled: false,
            accessibility_label: None,
            test_id: None,
            on_press: None,
        }
    }

    /// Creates a Liquid Glass pill button whose label updates reactively.
    pub fn reactive(label: impl Fn() -> SharedString + 'static) -> Self {
        Self {
            label: Rc::new(label),
            material: GlassMaterial::Clear,
            size: GlassSize::Md,
            icon: None,
            icon_position: IconPosition::End,
            tint: None,
            tint_rgb: None,
            text_color: None,
            pull: true,
            disabled: false,
            accessibility_label: None,
            test_id: None,
            on_press: None,
        }
    }

    /// Sets the surface material (`Clear`, `Tinted`, or `Frosted`).
    pub fn material(mut self, material: GlassMaterial) -> Self {
        self.material = material;
        self
    }

    /// Sets the button height and typography preset.
    pub fn size(mut self, size: GlassSize) -> Self {
        self.size = size;
        self
    }

    /// Adds a leading or trailing vector icon.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Controls whether the icon sits before or after the label.
    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.icon_position = position;
        self
    }

    /// Sets clear/frosted tint cover opacity (`0.0..=1.0`).
    pub fn tint(mut self, tint: f32) -> Self {
        self.tint = Some(tint.clamp(0.0, 1.0));
        self
    }

    /// Sets a custom normalized RGB tint color (`[r, g, b]` in `0.0..=1.0`).
    pub fn tint_rgb(mut self, rgb: [f32; 3]) -> Self {
        self.tint_rgb = Some(rgb);
        self
    }

    /// Overrides the label and icon ink color.
    pub fn text_color(mut self, color: AdaptiveColor) -> Self {
        self.text_color = Some(color);
        self
    }

    /// Enables or disables rubber-band gel pull while dragging.
    pub fn pull(mut self, enabled: bool) -> Self {
        self.pull = enabled;
        self
    }

    /// Disables pointer and keyboard activation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible label exposed to assistive technologies.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets a stable test identifier for headless and platform UI tests.
    pub fn test_id(mut self, id: &'static str) -> Self {
        self.test_id = Some(id);
        self
    }

    /// Registers the press handler invoked on click or keyboard activation.
    pub fn on_press(mut self, handler: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(handler));
        self
    }

    fn build_content(
        label_fn: Rc<dyn Fn() -> SharedString>,
        icon_name: Option<IconName>,
        icon_pos: IconPosition,
        metrics: SizeMetrics,
        ink: AdaptiveColor,
    ) -> View {
        let render_icon = move |name: IconName| icon(name, metrics.icon).text_color(ink);
        let label_el = text(move || label_fn())
            .text_size(px(metrics.font))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ink);

        let mut row = view()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(metrics.gap));
        if let Some(name) = icon_name
            && icon_pos == IconPosition::Start
        {
            row = row.child(render_icon(name));
        }
        row = row.child(label_el);
        if let Some(name) = icon_name
            && icon_pos == IconPosition::End
        {
            row = row.child(render_icon(name));
        }
        row
    }
    fn wrap_pull(
        btn: impl IntoElement,
        ctrl: GlassLayerController,
        hovered: Signal<bool>,
        pointer_pos: Signal<Point<Points>>,
        pull_enabled: bool,
    ) -> AnyElement {
        let pull_x = animated_value(0.0);
        let pull_y = animated_value(0.0);
        let gel_x = pull_x.interpolate(&PULL_INPUT, &PULL_OUTPUT);
        let gel_y = pull_y.interpolate(&PULL_INPUT, &PULL_OUTPUT);

        view()
            .flex_shrink_0()
            .when(pull_enabled, |v| {
                v.pan_enabled(true)
                    .pan_values(Some(&pull_x), Some(&pull_y))
                    .bind_translate_x(&gel_x)
                    .bind_translate_y(&gel_y)
                    .on_pan_start(move |_: &PanEvent| {
                        ctrl.on_press_down(pointer_pos.get_untracked(), false, dark());
                    })
                    .on_pan_end(move |_: &PanEvent| {
                        animate_spring(&pull_x, 0.0, PULL_RELEASE);
                        animate_spring(&pull_y, 0.0, PULL_RELEASE);
                        ctrl.on_press_up(hovered.get_untracked());
                    })
            })
            .child(btn)
            .into_element()
    }
}

impl IntoElement for GlassButton {
    fn into_element(self) -> AnyElement {
        let metrics = size_metrics(self.size);
        let (optics, initial_frost) = default_optics(self.material, self.tint);
        let ctrl = GlassLayerController::new(120.0, metrics.height, PAD_PT, initial_frost);
        let ready = signal(false);
        let hovered = signal(false);
        let pointer_pos = signal(point(px(60.0), px(metrics.height * 0.5)));

        let custom_tint = self.tint_rgb;
        let material = self.material;
        let underlay = glass_underlay(
            ctrl,
            GlassUnderlayConfig {
                material,
                optics,
                pad: PAD_PT,
                render_scale: 1.0,
            },
            move || stage_rgb(dark()),
            move || resolve_tint_rgb(material, custom_tint, dark()),
            ready,
        );

        let ink = self
            .text_color
            .unwrap_or_else(|| default_ink(material, custom_tint));
        let content = Self::build_content(
            Rc::clone(&self.label),
            self.icon,
            self.icon_position,
            metrics,
            ink,
        );

        let disabled = self.disabled;
        let on_press = self.on_press;
        let bg_fallback = fallback_bg(material, custom_tint);
        let border_fallback = fallback_border(material);

        let btn = button()
            .disabled(disabled)
            .when_some(self.accessibility_label, |b, l| b.accessibility_label(l))
            .when_some(self.test_id, |b, id| b.test_id(id))
            .relative()
            .flex_row()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .h(px(metrics.height))
            .px(px(metrics.pad_x))
            .rounded(RADIUS_PILL)
            .border(BORDER_HAIRLINE)
            .style_with(move |s| {
                if ready.get() {
                    s.bg(transparent_black()).border_color(transparent_black())
                } else {
                    s.bg(bg_fallback).border_color(border_fallback).shadow_sm()
                }
            })
            .focus_visible(|s| s.outline(px(2.0)).outline_color(ring))
            .disabled_style(|s| s.opacity(0.4))
            .on_layout(move |bounds: &Bounds<Points>| {
                ctrl.sync_layout(bounds);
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
                if !disabled {
                    ctrl.on_press_down(pointer_pos.get_untracked(), true, dark());
                }
            })
            .on_press_up(move || ctrl.on_press_up(hovered.get_untracked()))
            .on_press(move || {
                if !disabled && let Some(cb) = &on_press {
                    cb();
                }
            })
            .child(underlay)
            .child(content);

        Self::wrap_pull(btn, ctrl, hovered, pointer_pos, self.pull && !disabled)
    }
}

/// Convenience constructor for [`GlassButton`].
pub fn glass_button(label: impl Into<SharedString>) -> GlassButton {
    GlassButton::new(label)
}
