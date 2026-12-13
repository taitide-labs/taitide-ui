//! Liquid Glass `GlassBadge` floating tinted/clear glass pill whose text flows continuously
//! on the UI thread via `Animation::timing().looped(None)` (zero `set_interval` ticks, paused
//! under `reduce_motion()`, speeds up on hover).

#[cfg(test)]
mod tests;

use nsh_core::prelude::*;

use crate::tokens::{RADIUS_PILL, hex_rgb, stage_rgb};
use crate::ui::glass_layer::{
    GlassLayerController, GlassMaterial, GlassOptics, GlassUnderlayConfig, glass_underlay,
};

const PAD_PT: f32 = 12.0;
const HOVER_SPEED_MULTIPLIER: f32 = 3.5;
const MARQUEE_COPIES: usize = 4;

fn badge_optics(tint: f32) -> GlassOptics {
    let mirrors = tint <= 0.6;
    GlassOptics {
        corner_radius: 60.0,
        bevel: 42.0,
        refract: 22.0,
        magnify: 0.10,
        dispersion: 0.12,
        blur_center: 0.0,
        blur_edge: 2.2,
        frost_blur: 4.0,
        frost_mix: 0.5,
        frost_cover: tint.clamp(0.0, 1.0),
        shadow: 0.10,
        shadow_soft: 28.0,
        shadow_offset: 12.0,
        mirror_line: if mirrors { 0.85 } else { 0.0 },
        mirror_band: if mirrors { 0.55 } else { 0.0 },
        border_width: 1.0,
        border_alpha: 0.24,
        ..GlassOptics::CLEAR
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

/// Floating Liquid Glass pill with continuously flowing marquee text under a refracting rim.
pub struct GlassBadge {
    label: SharedString,
    material: GlassMaterial,
    tint: f32,
    tint_rgb: [f32; 3],
    text_color: AdaptiveColor,
    dot_color: Option<AdaptiveColor>,
    speed: f32,
    width: f32,
    height: f32,
    hovered_signal: Option<Signal<bool>>,
    test_id: Option<&'static str>,
}

impl GlassBadge {
    /// Creates a floating Liquid Glass badge with default brand-blue tint (`#3291ff`).
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            material: GlassMaterial::Clear,
            tint: 0.82,
            tint_rgb: hex_rgb(0x3291ff),
            text_color: AdaptiveColor::new(white(), white()),
            dot_color: None,
            speed: 0.4,
            width: 64.0,
            height: 22.0,
            hovered_signal: None,
            test_id: None,
        }
    }

    /// Sets the surface material (`Clear` default with tint veil, or `Tinted` / `Frosted`).
    pub fn material(mut self, material: GlassMaterial) -> Self {
        self.material = material;
        self
    }

    /// Sets tint veil opacity (`0.0..=1.0`, default `0.82`).
    pub fn tint(mut self, tint: f32) -> Self {
        self.tint = tint.clamp(0.0, 1.0);
        self
    }

    /// Sets the normalized RGB badge color (`[r, g, b]` in `0.0..=1.0`).
    pub fn tint_rgb(mut self, rgb: [f32; 3]) -> Self {
        self.tint_rgb = rgb;
        self
    }

    /// Overrides the label text color.
    pub fn text_color(mut self, color: AdaptiveColor) -> Self {
        self.text_color = color;
        self
    }

    /// Overrides the square separator dot color between marquee copies.
    pub fn dot_color(mut self, color: AdaptiveColor) -> Self {
        self.dot_color = Some(color);
        self
    }

    /// Sets resting loops per second (default `0.4`).
    pub fn speed(mut self, loops_per_sec: f32) -> Self {
        self.speed = loops_per_sec.max(0.05);
        self
    }

    /// Sets the badge pill width in points (default `64.0`).
    pub fn width(mut self, width_pt: f32) -> Self {
        self.width = width_pt.max(24.0);
        self
    }

    /// Sets the badge pill height in points (default `22.0`).
    pub fn height(mut self, height_pt: f32) -> Self {
        self.height = height_pt.max(16.0);
        self
    }

    /// Links an external hover signal (such as a parent card hover) to accelerate the marquee.
    pub fn hovered_signal(mut self, hovered: Signal<bool>) -> Self {
        self.hovered_signal = Some(hovered);
        self
    }

    /// Sets a stable test identifier.
    pub fn test_id(mut self, id: &'static str) -> Self {
        self.test_id = Some(id);
        self
    }
}

fn estimated_tile_width(label: &str) -> f32 {
    let chars = label.chars().count().max(1) as f32;
    (chars * 7.6 + 18.0).max(36.0)
}

fn build_marquee_strip(
    label: &SharedString,
    ink: AdaptiveColor,
    dot_ink: AdaptiveColor,
    offset_x: AnimatedValue,
    tile_w: f32,
) -> View {
    let mut strip = view()
        .flex_row()
        .items_center()
        .flex_shrink_0()
        .bind_translate_x(&offset_x);

    for _ in 0..MARQUEE_COPIES {
        strip = strip.child(
            view()
                .flex_row()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .w(px(tile_w))
                .gap(px(6.0))
                .child(
                    text(label.clone())
                        .text_size(px(12.0))
                        .line_height(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(ink),
                )
                .child(view().w(px(4.0)).h(px(4.0)).flex_shrink_0().bg(dot_ink)),
        );
    }
    strip
}

fn bind_marquee_effect(
    offset_x: AnimatedValue,
    self_hovered: Signal<bool>,
    external_hovered: Option<Signal<bool>>,
    base_speed: f32,
    tile_w: f32,
) {
    effect(move || {
        let reduced = reduce_motion();
        let fast = self_hovered.get() || external_hovered.is_some_and(|s| s.get());
        offset_x.stop();
        offset_x.set(0.0);
        if reduced {
            return;
        }
        let rate = if fast {
            base_speed * HOVER_SPEED_MULTIPLIER
        } else {
            base_speed
        };
        let duration_ms = (1000.0 / rate).clamp(240.0, 12_000.0);
        let anim = Animation::timing(&offset_x, -tile_w, Timing::new(duration_ms, Easing::Linear))
            .looped(None);
        drop(anim.start());
    });
}

impl IntoElement for GlassBadge {
    fn into_element(self) -> AnyElement {
        let optics = badge_optics(self.tint);
        let ctrl = GlassLayerController::new(self.width, self.height, PAD_PT, self.tint);
        let ready = signal(false);
        let self_hovered = signal(false);

        let tile_w = estimated_tile_width(&self.label);
        let offset_x = animated_value(0.0);
        bind_marquee_effect(
            offset_x,
            self_hovered,
            self.hovered_signal,
            self.speed,
            tile_w,
        );

        let tint_rgb = self.tint_rgb;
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
            move || tint_rgb,
            ready,
        );

        let fallback_bg = AdaptiveColor::new(
            rgb_to_hsla(tint_rgb, self.tint.max(0.85)),
            rgb_to_hsla(tint_rgb, self.tint.max(0.85)),
        );
        let ink = self.text_color;
        let dot_ink = self.dot_color.unwrap_or(ink);
        let label_for_static = self.label.clone();
        let label_for_marquee = self.label.clone();

        let track = dynamic(move || {
            if reduce_motion() {
                view()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .accessibility_elements_hidden(true)
                    .child(
                        text(label_for_static.clone())
                            .text_size(px(12.0))
                            .line_height(px(14.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(ink),
                    )
                    .into_element()
            } else {
                view()
                    .flex_1()
                    .flex_row()
                    .items_center()
                    .overflow_hidden()
                    .rounded(RADIUS_PILL)
                    .accessibility_elements_hidden(true)
                    .child(build_marquee_strip(
                        &label_for_marquee,
                        ink,
                        dot_ink,
                        offset_x,
                        tile_w,
                    ))
                    .into_element()
            }
        });

        view()
            .relative()
            .flex_row()
            .items_center()
            .flex_shrink_0()
            .w(px(self.width))
            .h(px(self.height))
            .rounded(RADIUS_PILL)
            .accessible(true)
            .label(self.label)
            .when_some(self.test_id, |v, id| v.test_id(id))
            .style_with(move |s| {
                if ready.get() {
                    s.bg(transparent_black())
                } else {
                    s.bg(fallback_bg).shadow_sm()
                }
            })
            .on_layout(move |bounds: &Bounds<Points>| ctrl.sync_layout(bounds))
            .on_mouse_enter(move |_: &MouseEvent| self_hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| self_hovered.set(false))
            .child(underlay)
            .child(track)
            .into_element()
    }
}

/// Convenience constructor for [`GlassBadge`].
pub fn glass_badge(label: impl Into<SharedString>) -> GlassBadge {
    GlassBadge::new(label)
}
