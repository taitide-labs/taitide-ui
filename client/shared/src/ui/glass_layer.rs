//! Core Liquid Glass surface underlay (`liquid_glass.wgsl`) and physics controller.

use nsh_core::prelude::*;
use nsh_core::shader::UniformValue;

use crate::motion::{
    DROPLET_IN, DROPLET_OUT, GLOW_FADE, GLOW_RISE, GLOW_RISE_SMALL, HOVER_X, HOVER_Y, LIGHT_FADE,
    LIGHT_RISE, PRESS, animate_spring,
};
use crate::shaders::liquid_glass_shader;

/// Visual material mode for a Liquid Glass surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GlassMaterial {
    /// Transparent refracting glass that bends and mirrors the backdrop.
    #[default]
    Clear,
    /// Solid tinted glass with specular rim, inner bevel shading, and drop shadow.
    Tinted,
    /// Frosted clear glass with golden-angle Gaussian blur and elevated tint veil.
    Frosted,
}

/// Standard component size presets matching `bilalgursen/liquid-glass`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GlassSize {
    /// Compact (`32pt` height).
    Sm,
    /// Standard (`40pt` height).
    #[default]
    Md,
    /// Large (`48pt` height).
    Lg,
    /// Hero pill (`56pt` height).
    Xl,
}

impl GlassSize {
    /// Target height in points for this size preset.
    pub const fn height_pt(self) -> f32 {
        match self {
            Self::Sm => 32.0,
            Self::Md => 40.0,
            Self::Lg => 48.0,
            Self::Xl => 56.0,
        }
    }

    /// Horizontal padding in points for this size preset.
    pub const fn padding_x_pt(self) -> f32 {
        match self {
            Self::Sm => 14.0,
            Self::Md => 18.0,
            Self::Lg => 22.0,
            Self::Xl => 26.0,
        }
    }
}

/// Optical configuration for `liquid_glass.wgsl` (design units at 120-unit reference height).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlassOptics {
    /// Corner radius in design units (`>= 60` yields a full pill).
    pub corner_radius: f32,
    /// Bevel width in design units.
    pub bevel: f32,
    /// Rim refraction pull in design units.
    pub refract: f32,
    /// Center magnification factor.
    pub magnify: f32,
    /// RGB chromatic dispersion factor.
    pub dispersion: f32,
    /// Clear-mode center softening radius in points.
    pub blur_center: f32,
    /// Clear-mode edge softening radius in points.
    pub blur_edge: f32,
    /// Frosted Gaussian deviation in design units (`0` disables frosting).
    pub frost_blur: f32,
    /// Blend between sharp refraction and frosted blur (`0..1`).
    pub frost_mix: f32,
    /// Tint cover opacity (`0` clear, `1` solid tint).
    pub frost_cover: f32,
    /// Rim refraction falloff exponent.
    pub bend_curve: f32,
    /// Bend band width as fraction of bevel.
    pub edge_band: f32,
    /// Backdrop color saturation multiplier.
    pub saturation: f32,
    /// Specular rim highlight intensity.
    pub rim: f32,
    /// Rim highlight width multiplier.
    pub rim_width: f32,
    /// Fresnel edge glow intensity.
    pub fresnel: f32,
    /// Inner bevel shading intensity.
    pub inner: f32,
    /// Top specular reflection intensity.
    pub top_refl: f32,
    /// Base top dimming floor.
    pub top_base: f32,
    /// Warm bottom caustic intensity.
    pub caustic: f32,
    /// Rim clear thinning factor for tinted glass.
    pub edge_clear: f32,
    /// Drop shadow opacity.
    pub shadow: f32,
    /// Drop shadow softness in design units.
    pub shadow_soft: f32,
    /// Drop shadow vertical offset in design units.
    pub shadow_offset: f32,
    /// `1.0` starts shadow flush at the edge (cards); `0.0` offsets softly (buttons).
    pub shadow_flush: f32,
    /// Rim mirror line intensity.
    pub mirror_line: f32,
    /// Rim mirror inner band intensity.
    pub mirror_band: f32,
    /// Rim mirror band depth in design units.
    pub mirror_depth: f32,
    /// Rim mirror darkening factor for dark neighbors.
    pub mirror_dim: f32,
    /// Rim mirror look reach in design units.
    pub mirror_reach: f32,
    /// Rim mirror color difference gain.
    pub mirror_gain: f32,
    /// Inner hairline border width in design units (`0` disables).
    pub border_width: f32,
    /// Inner hairline border opacity.
    pub border_alpha: f32,
    /// Optional Glisse bezel rim shine (`0..1`).
    pub bezel_shine: f32,
}

impl GlassOptics {
    /// Standard clear pill / button optics (`engine.ts`).
    pub const CLEAR: Self = Self {
        corner_radius: 60.0,
        bevel: 44.0,
        refract: 28.0,
        magnify: 0.04,
        dispersion: 0.14,
        blur_center: 0.25,
        blur_edge: 1.8,
        frost_blur: 0.0,
        frost_mix: 1.0,
        frost_cover: 0.08,
        bend_curve: 1.6,
        edge_band: 0.35,
        saturation: 1.12,
        rim: 0.58,
        rim_width: 1.0,
        fresnel: 0.06,
        inner: 0.11,
        top_refl: 0.28,
        top_base: 0.02,
        caustic: 0.08,
        edge_clear: 0.0,
        shadow: 0.14,
        shadow_soft: 34.0,
        shadow_offset: 20.0,
        shadow_flush: 0.0,
        mirror_line: 0.9,
        mirror_band: 0.65,
        mirror_depth: 32.0,
        mirror_dim: 0.65,
        mirror_reach: 56.0,
        mirror_gain: 1.8,
        border_width: 1.2,
        border_alpha: 0.22,
        bezel_shine: 0.0,
    };

    /// Tinted solid glass optics (colored accent buttons).
    pub const TINTED: Self = Self {
        refract: 0.0,
        magnify: 0.0,
        dispersion: 0.0,
        blur_center: 0.0,
        blur_edge: 0.0,
        frost_cover: 1.0,
        edge_clear: 0.18,
        rim: 0.52,
        inner: 0.14,
        top_refl: 0.32,
        shadow: 0.16,
        mirror_line: 0.0,
        mirror_band: 0.0,
        border_alpha: 0.18,
        ..Self::CLEAR
    };

    /// Frosted surface optics (inputs, badges, pills with soft blur).
    pub const FROSTED: Self = Self {
        refract: 22.0,
        frost_blur: 10.0,
        frost_mix: 0.92,
        frost_cover: 0.28,
        saturation: 1.22,
        rim: 0.5,
        inner: 0.08,
        top_refl: 0.2,
        shadow: 0.12,
        mirror_line: 0.45,
        mirror_band: 0.35,
        border_alpha: 0.26,
        ..Self::CLEAR
    };

    /// Frosted card surface optics (flush shadow, generous frost blur).
    pub const CARD: Self = Self {
        corner_radius: 26.0,
        bevel: 28.0,
        refract: 18.0,
        frost_blur: 14.0,
        frost_mix: 0.96,
        frost_cover: 0.34,
        saturation: 1.18,
        rim: 0.42,
        inner: 0.07,
        top_refl: 0.18,
        caustic: 0.04,
        shadow: 0.16,
        shadow_soft: 28.0,
        shadow_offset: 14.0,
        shadow_flush: 1.0,
        mirror_line: 0.3,
        mirror_band: 0.25,
        border_alpha: 0.28,
        ..Self::CLEAR
    };

    /// Gooey / morphing popup panel optics (Select, Dropdown, Menu, Popover, Dialog).
    pub const POPUP: Self = Self {
        corner_radius: 24.0,
        bevel: 26.0,
        refract: 20.0,
        frost_blur: 16.0,
        frost_mix: 1.0,
        frost_cover: 0.42,
        saturation: 1.25,
        rim: 0.48,
        inner: 0.08,
        top_refl: 0.22,
        caustic: 0.05,
        shadow: 0.2,
        shadow_soft: 34.0,
        shadow_offset: 18.0,
        shadow_flush: 1.0,
        mirror_line: 0.25,
        mirror_band: 0.2,
        border_alpha: 0.3,
        ..Self::CLEAR
    };

    /// Sliding Tabs / Segmented refracting lens optics.
    pub const LENS: Self = Self {
        corner_radius: 60.0,
        bevel: 52.0,
        refract: 34.0,
        magnify: 0.08,
        dispersion: 0.16,
        blur_center: 0.2,
        blur_edge: 1.8,
        frost_blur: 0.0,
        frost_cover: 0.06,
        saturation: 1.16,
        rim: 0.64,
        fresnel: 0.08,
        inner: 0.11,
        top_refl: 0.3,
        caustic: 0.09,
        shadow: 0.14,
        shadow_soft: 28.0,
        shadow_offset: 14.0,
        shadow_flush: 0.0,
        border_alpha: 0.22,
        ..Self::CLEAR
    };
}

/// Clamped, finite uniform geometry derived from a Liquid Glass box and display scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlassBoxGeometry {
    /// Scaled half-width in points (`> 0`).
    pub half_w: f32,
    /// Scaled half-height in points (`> 0`).
    pub half_h: f32,
    /// Points per design unit (`(height / 120.0).max(0.05)`).
    pub unit: f32,
    /// Corner radius in points, guaranteed `0.0 <= radius <= min(half_w, half_h)`.
    pub radius: f32,
}

impl GlassBoxGeometry {
    /// Computes finite, clamped shader geometry from `(width, height, corner_radius_du, scale)`.
    pub fn from_box(width: f32, height: f32, corner_radius_du: f32, scale: f32) -> Self {
        let w = if width.is_finite() {
            width.max(1.0)
        } else {
            1.0
        };
        let h = if height.is_finite() {
            height.max(1.0)
        } else {
            1.0
        };
        let s = if scale.is_finite() {
            scale.clamp(0.25, 4.0)
        } else {
            1.0
        };
        let unit = (h / 120.0).max(0.05);
        let half_w = w * 0.5 * s;
        let half_h = h * 0.5 * s;
        let raw_radius = if corner_radius_du.is_finite() {
            corner_radius_du.max(0.0) * unit * s
        } else {
            0.0
        };
        let radius = raw_radius.min(half_w.min(half_h));
        Self {
            half_w,
            half_h,
            unit,
            radius,
        }
    }
}

/// Geometry target for a secondary melted glass blob (`GlassPopup` gooey neck / morph).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BlobTarget {
    /// Center X relative to host center (design units).
    pub x: f32,
    /// Center Y relative to host center (design units).
    pub y: f32,
    /// Half-width (design units).
    pub hx: f32,
    /// Half-height (design units).
    pub hy: f32,
    /// Corner radius (design units).
    pub r: f32,
    /// Smooth-union bridge softness (`0` disables blob).
    pub k: f32,
}

/// `Copy` physics controller holding native GPU-thread [`AnimatedValue`]s for a Liquid Glass surface.
#[derive(Clone, Copy)]
pub struct GlassLayerController {
    /// Body center X in shader-box points.
    pub cx: AnimatedValue,
    /// Body center Y in shader-box points.
    pub cy: AnimatedValue,
    /// Body half-width in points.
    pub hx: AnimatedValue,
    /// Body half-height in points.
    pub hy: AnimatedValue,
    /// Horizontal swell / wobble scale (`1.0` at rest).
    pub stretch_x: AnimatedValue,
    /// Vertical swell / wobble scale (`1.0` at rest).
    pub stretch_y: AnimatedValue,
    /// Body horizontal shift while a droplet separates (design units).
    pub body_x: AnimatedValue,
    /// Points per design unit (`height / 120.0`).
    pub unit: AnimatedValue,
    /// Primary droplet center X relative to center (design units).
    pub drop_x: AnimatedValue,
    /// Primary droplet radius (design units, `0` = none).
    pub drop_r: AnimatedValue,
    /// Primary droplet smooth-union bridge softness (design units).
    pub drop_k: AnimatedValue,
    /// Secondary melted blob center X (design units).
    pub blob_x: AnimatedValue,
    /// Secondary melted blob center Y (design units).
    pub blob_y: AnimatedValue,
    /// Secondary melted blob half-width (design units).
    pub blob_hx: AnimatedValue,
    /// Secondary melted blob half-height (design units).
    pub blob_hy: AnimatedValue,
    /// Secondary melted blob corner radius (design units).
    pub blob_r: AnimatedValue,
    /// Secondary melted blob bridge softness (`0` = disabled).
    pub blob_k: AnimatedValue,
    /// Blob neck pinch center X (design units).
    pub blob_neck_x: AnimatedValue,
    /// Blob neck pinch width (`0` = disabled).
    pub blob_neck_w: AnimatedValue,
    /// Press `GLOW` center X (design units).
    pub glow_x: AnimatedValue,
    /// Press `GLOW` center Y (design units).
    pub glow_y: AnimatedValue,
    /// Press `GLOW` spread radius (design units).
    pub glow_r: AnimatedValue,
    /// Press `GLOW` intensity (`0` at rest).
    pub glow_amount: AnimatedValue,
    /// Pointer `LIGHT` center X (design units).
    pub light_x: AnimatedValue,
    /// Pointer `LIGHT` center Y (design units).
    pub light_y: AnimatedValue,
    /// Pointer `LIGHT` radius (design units).
    pub light_r: AnimatedValue,
    /// Pointer `LIGHT` opacity (`0` at rest).
    pub light_amount: AnimatedValue,
    /// Cursor rim direction X.
    pub light_dir_x: AnimatedValue,
    /// Cursor rim direction Y.
    pub light_dir_y: AnimatedValue,
    /// Cursor rim lean blend (`0..1`).
    pub light_mix: AnimatedValue,
    /// Animated frost tint cover (`0..1`).
    pub frost: AnimatedValue,
    width_pt: Signal<f32>,
    height_pt: Signal<f32>,
    pad_pt: f32,
}

impl GlassLayerController {
    /// Creates a new physics controller initialized for a box of `width × height` points with `pad` bleed.
    pub fn new(width: f32, height: f32, pad: f32, initial_frost: f32) -> Self {
        let w = width.max(1.0);
        let h = height.max(1.0);
        Self {
            cx: animated_value(pad + w * 0.5),
            cy: animated_value(pad + h * 0.5),
            hx: animated_value(w * 0.5),
            hy: animated_value(h * 0.5),
            stretch_x: animated_value(1.0),
            stretch_y: animated_value(1.0),
            body_x: animated_value(0.0),
            unit: animated_value((h / 120.0).max(0.05)),
            drop_x: animated_value(0.0),
            drop_r: animated_value(0.0),
            drop_k: animated_value(0.0),
            blob_x: animated_value(0.0),
            blob_y: animated_value(0.0),
            blob_hx: animated_value(0.0),
            blob_hy: animated_value(0.0),
            blob_r: animated_value(20.0),
            blob_k: animated_value(0.0),
            blob_neck_x: animated_value(0.0),
            blob_neck_w: animated_value(0.0),
            glow_x: animated_value(0.0),
            glow_y: animated_value(0.0),
            glow_r: animated_value(160.0),
            glow_amount: animated_value(0.0),
            light_x: animated_value(0.0),
            light_y: animated_value(0.0),
            light_r: animated_value(120.0),
            light_amount: animated_value(0.0),
            light_dir_x: animated_value(0.0),
            light_dir_y: animated_value(-1.0),
            light_mix: animated_value(0.0),
            frost: animated_value(initial_frost),
            width_pt: signal(w),
            height_pt: signal(h),
            pad_pt: pad,
        }
    }

    /// Updates geometry uniforms from an NSH `on_layout` measurement.
    pub fn sync_layout(&self, bounds: &Bounds<Points>) {
        let w = bounds.size.width.0.max(1.0);
        let h = bounds.size.height.0.max(1.0);
        self.width_pt.set(w);
        self.height_pt.set(h);
        self.cx.set(self.pad_pt + w * 0.5);
        self.cy.set(self.pad_pt + h * 0.5);
        self.hx.set(w * 0.5);
        self.hy.set(h * 0.5);
        self.unit.set((h / 120.0).max(0.05));
    }

    /// Triggers out-of-phase liquid hover wobble (`HOVER_X` + `HOVER_Y`).
    pub fn on_hover_enter(&self) {
        animate_spring(&self.stretch_x, 1.045, HOVER_X);
        animate_spring(&self.stretch_y, 1.035, HOVER_Y);
    }

    /// Returns liquid swell and cursor rim lean smoothly to rest.
    pub fn on_hover_leave(&self) {
        animate_spring(&self.stretch_x, 1.0, HOVER_X);
        animate_spring(&self.stretch_y, 1.0, HOVER_Y);
        animate_spring(&self.light_mix, 0.0, LIGHT_FADE);
    }

    /// Aims the directional rim highlight toward `local_pos` (in host points).
    pub fn on_mouse_move(&self, local_pos: Point<Points>) {
        let dx = local_pos.x.0 - self.width_pt.get() * 0.5;
        let dy = local_pos.y.0 - self.height_pt.get() * 0.5;
        let len = dx.hypot(dy);
        if len > 0.5 {
            self.light_dir_x.set(dx / len);
            self.light_dir_y.set(dy / len);
            self.light_mix.set(1.0);
        }
    }

    /// Starts press swell, pointer `LIGHT`, and optional button `GLOW` at `local_pos`.
    pub fn on_press_down(&self, local_pos: Point<Points>, is_button: bool, is_dark: bool) {
        let w = self.width_pt.get().max(1.0);
        let h = self.height_pt.get().max(1.0);
        let unit = (h / 120.0).max(0.05);
        let rx = (local_pos.x.0 - w * 0.5) / unit;
        let ry = (local_pos.y.0 - h * 0.5) / unit;
        let span = (0.9 * w.max(h)).clamp(36.0, 180.0) / unit;

        animate_spring(&self.stretch_x, 1.08, PRESS);
        animate_spring(&self.stretch_y, 1.08, PRESS);

        self.light_x.set(rx);
        self.light_y.set(ry);
        self.light_r.set(span);
        let strength = if is_dark { 0.16 } else { 0.30 };
        animate_spring(&self.light_amount, strength, LIGHT_RISE);

        if is_button {
            self.fire_glow(rx, ry, w / h < 2.2);
        }
    }

    /// Releases press swell and pointer `LIGHT`.
    pub fn on_press_up(&self, hovered: bool) {
        let (tx, ty) = if hovered { (1.04, 1.04) } else { (1.0, 1.0) };
        animate_spring(&self.stretch_x, tx, PRESS);
        animate_spring(&self.stretch_y, ty, PRESS);
        animate_spring(&self.light_amount, 0.0, LIGHT_FADE);
    }

    /// Fires a centered press `GLOW` and swell nod (used on async success / tab landing).
    pub fn trigger_glow_pulse(&self) {
        let w = self.width_pt.get().max(1.0);
        let h = self.height_pt.get().max(1.0);
        self.fire_glow(0.0, 0.0, w / h < 2.2);
        if !reduce_motion() {
            let nod = Animation::sequence([
                Animation::parallel([
                    Animation::spring(&self.stretch_x, 1.08, PRESS.to_spring()),
                    Animation::spring(&self.stretch_y, 1.07, PRESS.to_spring()),
                ]),
                Animation::delay(160.0),
                Animation::parallel([
                    Animation::spring(&self.stretch_x, 1.0, HOVER_X.to_spring()),
                    Animation::spring(&self.stretch_y, 1.0, HOVER_Y.to_spring()),
                ]),
            ]);
            drop(nod.start());
        }
    }

    /// Animates the primary separating/merging droplet (`ActionButton` / `Carousel`).
    pub fn set_droplet(&self, apart: bool, offset_x_du: f32, radius_du: f32, bridge_k_du: f32) {
        let spec = if apart { DROPLET_OUT } else { DROPLET_IN };
        animate_spring(&self.drop_x, if apart { offset_x_du } else { 0.0 }, spec);
        animate_spring(&self.drop_r, if apart { radius_du } else { 0.0 }, spec);
        animate_spring(&self.drop_k, bridge_k_du, spec);
        animate_spring(
            &self.body_x,
            if apart { -radius_du * 0.2 } else { 0.0 },
            spec,
        );
    }

    /// Animates a secondary melted glass box (`GlassPopup` gooey neck / morph).
    pub fn set_blob(&self, target: BlobTarget, spring: Spring) {
        let drive = |val: &AnimatedValue, to: f32| {
            if reduce_motion() {
                val.set(to);
            } else {
                drop(val.spring(to, spring));
            }
        };
        drive(&self.blob_x, target.x);
        drive(&self.blob_y, target.y);
        drive(&self.blob_hx, target.hx);
        drive(&self.blob_hy, target.hy);
        drive(&self.blob_r, target.r);
        drive(&self.blob_k, target.k);
    }

    /// Animates the frosted tint veil (`0.0` clear to `1.0` solid tint).
    pub fn set_frost(&self, frost: f32) {
        animate_spring(&self.frost, frost.clamp(0.0, 1.0), PRESS);
    }

    fn fire_glow(&self, rx: f32, ry: f32, small: bool) {
        self.glow_x.set(rx);
        self.glow_y.set(ry);
        if reduce_motion() {
            self.glow_amount.set(0.0);
            return;
        }
        let reach = if small { 84.0 } else { 198.0 };
        let spread = if small { 84.0 } else { 360.0 };
        let rise = if small { GLOW_RISE_SMALL } else { GLOW_RISE };
        self.glow_r.set(reach);
        let seq = Animation::sequence([
            Animation::spring(&self.glow_amount, 3.55, rise.to_spring()),
            Animation::delay(200.0),
            Animation::parallel([
                Animation::spring(&self.glow_amount, 0.0, GLOW_FADE.to_spring()),
                Animation::spring(&self.glow_r, reach + spread, GLOW_FADE.to_spring()),
            ]),
        ]);
        drop(seq.start());
    }
}

/// Configuration bundle for [`glass_underlay`].
#[derive(Clone, Copy)]
pub struct GlassUnderlayConfig {
    /// Material mode (`Clear`, `Tinted`, or `Frosted`).
    pub material: GlassMaterial,
    /// Optical parameters in design units.
    pub optics: GlassOptics,
    /// Negative inset bleed margin in points (matches `controller`'s `pad`).
    pub pad: f32,
    /// Optional render scale (`0.5` recommended for large frosted cards, `1.0` for crisp pills).
    pub render_scale: f32,
}

impl Default for GlassUnderlayConfig {
    fn default() -> Self {
        Self {
            material: GlassMaterial::Clear,
            optics: GlassOptics::CLEAR,
            pad: 24.0,
            render_scale: 1.0,
        }
    }
}

fn bind_animated_uniforms(layer: ShaderView, ctrl: GlassLayerController) -> ShaderView {
    layer
        .uniform("cx", &ctrl.cx)
        .uniform("cy", &ctrl.cy)
        .uniform("hx", &ctrl.hx)
        .uniform("hy", &ctrl.hy)
        .uniform("stretch_x", &ctrl.stretch_x)
        .uniform("stretch_y", &ctrl.stretch_y)
        .uniform("body_x", &ctrl.body_x)
        .uniform("unit", &ctrl.unit)
        .uniform("drop_x", &ctrl.drop_x)
        .uniform("drop_r", &ctrl.drop_r)
        .uniform("drop_k", &ctrl.drop_k)
        .uniform("drop_count", 0.0_f32)
        .uniform("blob_x", &ctrl.blob_x)
        .uniform("blob_y", &ctrl.blob_y)
        .uniform("blob_hx", &ctrl.blob_hx)
        .uniform("blob_hy", &ctrl.blob_hy)
        .uniform("blob_r", &ctrl.blob_r)
        .uniform("blob_k", &ctrl.blob_k)
        .uniform("blob_neck_x", &ctrl.blob_neck_x)
        .uniform("blob_neck_w", &ctrl.blob_neck_w)
        .uniform("glow_x", &ctrl.glow_x)
        .uniform("glow_y", &ctrl.glow_y)
        .uniform("glow_r", &ctrl.glow_r)
        .uniform("glow_amount", &ctrl.glow_amount)
        .uniform("light_x", &ctrl.light_x)
        .uniform("light_y", &ctrl.light_y)
        .uniform("light_r", &ctrl.light_r)
        .uniform("light_amount", &ctrl.light_amount)
        .uniform("light_dir_x", &ctrl.light_dir_x)
        .uniform("light_dir_y", &ctrl.light_dir_y)
        .uniform("light_mix", &ctrl.light_mix)
        .uniform("frost", &ctrl.frost)
}

fn bind_optical_uniforms(layer: ShaderView, config: GlassUnderlayConfig) -> ShaderView {
    let o = config.optics;
    let textured = match config.material {
        GlassMaterial::Clear | GlassMaterial::Frosted => 1.0_f32,
        GlassMaterial::Tinted => 0.0_f32,
    };
    let frost_blur = match config.material {
        GlassMaterial::Frosted => o.frost_blur.max(8.0),
        GlassMaterial::Clear | GlassMaterial::Tinted => o.frost_blur,
    };
    let empty_drops = vec![UniformValue::from([0.0_f32; 4]); 4];
    layer
        .uniform("corners", [o.corner_radius; 4])
        .uniform("optics0", [o.bevel, o.refract, o.magnify, o.dispersion])
        .uniform(
            "optics1",
            [o.blur_center, o.blur_edge, frost_blur, o.frost_mix],
        )
        .uniform(
            "optics2",
            [o.bend_curve, o.edge_band, o.saturation, textured],
        )
        .uniform("lighting0", [o.rim, o.rim_width, o.fresnel, o.inner])
        .uniform(
            "lighting1",
            [o.top_refl, o.top_base, o.caustic, o.edge_clear],
        )
        .uniform(
            "shadow0",
            [o.shadow, o.shadow_soft, o.shadow_offset, o.shadow_flush],
        )
        .uniform(
            "mirror0",
            [o.mirror_line, o.mirror_band, o.mirror_depth, o.mirror_dim],
        )
        .uniform("mirror1", [o.mirror_reach, o.mirror_gain, 0.6, 1.0])
        .uniform("halo0", [0.0_f32, 0.0, 1.0, o.bezel_shine])
        .uniform("room0", [0.0_f32, 0.0, o.border_width, o.border_alpha])
        .uniform("outline_rgba", [0.0_f32; 4])
        .uniform("outline_width", 0.0_f32)
        .uniform("drops", empty_drops)
}

/// Mounts the negative-inset `liquid_glass.wgsl` underlay behind native children.
///
/// Follows the G1 cross-platform invariant (`overflow = 0`, `PointerEvents::None`, no `rounded` clip).
/// Flips `ready` to `true` once the GPU pipeline renders its first frame, or `false` on refusal.
pub fn glass_underlay(
    ctrl: GlassLayerController,
    config: GlassUnderlayConfig,
    surface_rgb: impl Fn() -> [f32; 3] + 'static,
    tint_rgb: impl Fn() -> [f32; 3] + 'static,
    ready: Signal<bool>,
) -> AnyElement {
    let surface_fn = std::rc::Rc::new(surface_rgb);
    let tint_fn = std::rc::Rc::new(tint_rgb);
    let backdrop_epoch = crate::sweep::use_sweep().map(|s| s.backdrop_epoch());
    when(
        move || shaders_available() && liquid_glass_shader().is_some(),
        move || {
            let s_outer = std::rc::Rc::clone(&surface_fn);
            let t_outer = std::rc::Rc::clone(&tint_fn);
            dynamic(move || {
                let _theme = dark();
                if let Some(ep) = backdrop_epoch {
                    let _ = ep.get();
                }
                let Some(program) = liquid_glass_shader() else {
                    return view().into_element();
                };
                let pad = px(-config.pad);
                let s_fn = std::rc::Rc::clone(&s_outer);
                let t_fn = std::rc::Rc::clone(&t_outer);
                let base = shader()
                    .source(program)
                    .absolute()
                    .top(pad)
                    .right(pad)
                    .bottom(pad)
                    .left(pad)
                    .pointer_events(PointerEvents::None)
                    .render_scale(config.render_scale)
                    .on_ready(move || ready.set(true))
                    .on_error(move |_: &nsh_core::element::ShaderErrorEvent| ready.set(false))
                    .uniform("surface_rgb", move || {
                        let [r, g, b] = s_fn();
                        [r, g, b, 1.0]
                    })
                    .uniform("tint_rgb", move || {
                        let [r, g, b] = t_fn();
                        [r, g, b, 1.0]
                    })
                    .uniform("border_rgb", [1.0_f32, 1.0, 1.0, 1.0]);
                let base = bind_animated_uniforms(base, ctrl);
                bind_optical_uniforms(base, config).into_element()
            })
            .into_element()
        },
    )
    .into_element()
}
