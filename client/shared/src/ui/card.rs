//! Liquid Glass `GlassCard` frosted/clear container card (`GlassOptics::CARD`, rounded-28pt,
//! optional `render_scale(0.5)` for heavy frost performance while children remain crisp 1× Retina).

#[cfg(test)]
mod tests;

use nsh_core::prelude::*;

use crate::tokens::{BORDER_HAIRLINE, foreground, hex_rgb, stage_rgb};
use crate::ui::glass_layer::{
    GlassLayerController, GlassMaterial, GlassOptics, GlassUnderlayConfig, glass_underlay,
};

const PAD_PT: f32 = 28.0;
const LIGHT_TINT: f32 = 0.85;
const DARK_TINT: f32 = 0.62;
const DEFAULT_RADIUS_PT: f32 = 28.0;
const DEFAULT_BLUR_DU: f32 = 14.0;
const DEFAULT_RENDER_SCALE: f32 = 0.5;

fn rgb_to_hsla(rgb: [f32; 3], a: f32) -> Hsla {
    Rgba {
        r: rgb[0],
        g: rgb[1],
        b: rgb[2],
        a,
    }
    .into()
}

fn card_frost_for_theme(material: GlassMaterial, tint: Option<f32>, is_dark: bool) -> f32 {
    match material {
        GlassMaterial::Tinted => 1.0,
        GlassMaterial::Clear | GlassMaterial::Frosted => match tint {
            Some(t) => t.clamp(0.0, 1.0),
            None => {
                if is_dark {
                    DARK_TINT
                } else {
                    LIGHT_TINT
                }
            }
        },
    }
}

fn card_tint_rgb(custom: Option<[f32; 3]>, is_dark: bool) -> [f32; 3] {
    if let Some(rgb) = custom {
        return rgb;
    }
    if is_dark {
        hex_rgb(0x282828)
    } else {
        [1.0, 1.0, 1.0]
    }
}

fn card_fallback_bg(
    material: GlassMaterial,
    tint: Option<f32>,
    custom: Option<[f32; 3]>,
) -> AdaptiveColor {
    let light_a = card_frost_for_theme(material, tint, false);
    let dark_a = card_frost_for_theme(material, tint, true);
    let light_rgb = card_tint_rgb(custom, false);
    let dark_rgb = card_tint_rgb(custom, true);
    AdaptiveColor::new(
        rgb_to_hsla(light_rgb, light_a),
        rgb_to_hsla(dark_rgb, dark_a),
    )
}

fn card_fallback_border() -> AdaptiveColor {
    AdaptiveColor::new(
        rgb_to_hsla([0.0, 0.0, 0.0], 0.08),
        rgb_to_hsla([1.0, 1.0, 1.0], 0.45),
    )
}

/// Frosted or clear Liquid Glass container card whose refracting rim bends live content behind it.
pub struct GlassCard {
    material: GlassMaterial,
    tint: Option<f32>,
    tint_rgb: Option<[f32; 3]>,
    blur: f32,
    radius: f32,
    render_scale: f32,
    optics: GlassOptics,
    width: Option<f32>,
    height: Option<f32>,
    padding: f32,
    gap: f32,
    justify_between: bool,
    accessibility_label: Option<SharedString>,
    test_id: Option<&'static str>,
    children: Vec<AnyElement>,
}

impl Default for GlassCard {
    fn default() -> Self {
        Self::new()
    }
}

impl GlassCard {
    /// Creates a frosted Liquid Glass card (`rounded-28pt`, `render_scale(0.5)`).
    pub fn new() -> Self {
        Self {
            material: GlassMaterial::Frosted,
            tint: None,
            tint_rgb: None,
            blur: DEFAULT_BLUR_DU,
            radius: DEFAULT_RADIUS_PT,
            render_scale: DEFAULT_RENDER_SCALE,
            optics: GlassOptics::CARD,
            width: None,
            height: None,
            padding: 16.0,
            gap: 0.0,
            justify_between: false,
            accessibility_label: None,
            test_id: None,
            children: Vec::new(),
        }
    }

    /// Sets the surface material (`Frosted` default, `Clear`, or `Tinted`).
    pub fn material(mut self, material: GlassMaterial) -> Self {
        self.material = material;
        self
    }

    /// Overrides the tint veil opacity (`0.0..=1.0`) in both light and dark modes.
    pub fn tint(mut self, tint: f32) -> Self {
        self.tint = Some(tint.clamp(0.0, 1.0));
        self
    }

    /// Overrides the normalized RGB card tint color.
    pub fn tint_rgb(mut self, rgb: [f32; 3]) -> Self {
        self.tint_rgb = Some(rgb);
        self
    }

    /// Sets the frosted Gaussian blur sigma in design units (`0.0` produces crisp clear glass).
    pub fn blur(mut self, blur_du: f32) -> Self {
        self.blur = blur_du.max(0.0);
        if self.blur <= 0.05 && self.material == GlassMaterial::Frosted {
            self.material = GlassMaterial::Clear;
        }
        self
    }

    /// Sets the card corner radius in points (default `28.0`).
    pub fn radius(mut self, radius_pt: f32) -> Self {
        self.radius = radius_pt.max(0.0);
        self
    }

    /// Sets the shader underlay render scale (`0.5` default for heavy frost; children stay 1×).
    pub fn render_scale(mut self, scale: f32) -> Self {
        self.render_scale = scale.clamp(0.25, 1.0);
        self
    }

    /// Replaces the base optical preset (defaults to [`GlassOptics::CARD`]).
    pub fn optics(mut self, optics: GlassOptics) -> Self {
        self.optics = optics;
        self
    }

    /// Fixes the card width in points.
    pub fn width(mut self, width_pt: f32) -> Self {
        self.width = Some(width_pt);
        self
    }

    /// Fixes the card height in points.
    pub fn height(mut self, height_pt: f32) -> Self {
        self.height = Some(height_pt);
        self
    }

    /// Sets equal width and height in points (e.g. `176.0` for `size-44` weather widget).
    pub fn square(mut self, side_pt: f32) -> Self {
        self.width = Some(side_pt);
        self.height = Some(side_pt);
        self
    }

    /// Sets uniform inner padding in points (default `16.0`).
    pub fn padding(mut self, padding_pt: f32) -> Self {
        self.padding = padding_pt.max(0.0);
        self
    }

    /// Sets vertical gap between children in points.
    pub fn gap(mut self, gap_pt: f32) -> Self {
        self.gap = gap_pt.max(0.0);
        self
    }

    /// Spaces children across the vertical axis (`justify-between`).
    pub fn justify_between(mut self, enabled: bool) -> Self {
        self.justify_between = enabled;
        self
    }

    /// Sets an optional accessible region label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets a stable test identifier.
    pub fn test_id(mut self, id: &'static str) -> Self {
        self.test_id = Some(id);
        self
    }

    /// Appends a child element rendered crisply above the glass surface.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_element());
        self
    }

    /// Appends multiple child elements.
    pub fn children(mut self, children: impl IntoIterator<Item = AnyElement>) -> Self {
        self.children.extend(children);
        self
    }
}

impl IntoElement for GlassCard {
    fn into_element(self) -> AnyElement {
        let initial_frost = card_frost_for_theme(self.material, self.tint, dark());
        let init_w = self.width.unwrap_or(240.0);
        let init_h = self.height.unwrap_or(176.0);
        let ctrl = GlassLayerController::new(init_w, init_h, PAD_PT, initial_frost);
        let ready = signal(false);

        let material = self.material;
        let tint_override = self.tint;
        effect(move || {
            let next_frost = card_frost_for_theme(material, tint_override, dark());
            ctrl.set_frost(next_frost);
        });

        let mut optics = self.optics;
        optics.frost_blur = self.blur;
        optics.frost_cover = initial_frost;
        optics.corner_radius = (self.radius / (init_h / 120.0).max(0.1)).clamp(8.0, 60.0);

        let custom_rgb = self.tint_rgb;
        let underlay = glass_underlay(
            ctrl,
            GlassUnderlayConfig {
                material,
                optics,
                pad: PAD_PT,
                render_scale: self.render_scale,
            },
            move || stage_rgb(dark()),
            move || card_tint_rgb(custom_rgb, dark()),
            ready,
        );

        let bg_fallback = card_fallback_bg(material, tint_override, custom_rgb);
        let border_fallback = card_fallback_border();

        let mut container = view()
            .relative()
            .flex_col()
            .flex_shrink_0()
            .text_base()
            .text_color(foreground)
            .p(px(self.padding))
            .rounded(px(self.radius))
            .border(BORDER_HAIRLINE)
            .when_some(self.width, |v, w| v.w(px(w)))
            .when_some(self.height, |v, h| v.h(px(h)))
            .when(self.gap > 0.0, |v| v.gap(px(self.gap)))
            .when(self.justify_between, |v| v.justify_between())
            .when_some(self.accessibility_label, |v, l| v.label(l))
            .when_some(self.test_id, |v, id| v.test_id(id))
            .style_with(move |s| {
                if ready.get() {
                    s.bg(transparent_black()).border_color(transparent_black())
                } else {
                    s.bg(bg_fallback).border_color(border_fallback).shadow_lg()
                }
            })
            .on_layout(move |bounds: &Bounds<Points>| ctrl.sync_layout(bounds))
            .child(underlay);

        for child in self.children {
            container = container.child(child);
        }

        container.into_element()
    }
}

/// Convenience constructor for [`GlassCard`].
pub fn glass_card() -> GlassCard {
    GlassCard::new()
}
