//! Controls lens underlay (`control_lens.wgsl`) for Slider, Switch, and Checkbox.

use nsh_core::prelude::*;

use crate::motion::{DRAG, HOVER_X, HOVER_Y, LIGHT_FADE, LIGHT_RISE, PRESS, animate_spring};
use crate::shaders::control_lens_shader;
use crate::tokens::{control_frost_center_rgb, control_frost_edge_rgb, control_surface_rgb};

/// Optical defaults matching `controls/glass/physics.ts` (`sliderOptics`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ControlLensOptics {
    /// Points per design unit.
    pub unit: f32,
    /// Resting thumb height in design units.
    pub rest_height: f32,
    /// Expanded lens corner radius in design units.
    pub corner_radius: f32,
    /// Expanded bevel width in design units.
    pub bevel_width: f32,
    /// Pressed refraction strength.
    pub refraction: f32,
    /// Resting refraction strength.
    pub rest_refraction: f32,
    /// Center magnification when pressed.
    pub magnification: f32,
    /// Chromatic dispersion strength.
    pub dispersion: f32,
    /// Center blur radius in points.
    pub blur_center: f32,
    /// Edge blur radius in points.
    pub blur_edge: f32,
    /// Resting frost opacity (`0..1`; `1.0` = frosted white/dark knob at rest, `0.0` = clear lens).
    pub frost_at_rest: f32,
    /// Specular rim highlight intensity.
    pub rim_intensity: f32,
    /// Top reflection strength.
    pub top_reflection: f32,
    /// Inner bevel shading intensity.
    pub inner_shading: f32,
    /// Warm bottom caustic strength.
    pub caustic_strength: f32,
    /// Drop shadow opacity.
    pub shadow_opacity: f32,
    /// Drop shadow softness in design units.
    pub shadow_softness: f32,
    /// Drop shadow vertical offset in design units.
    pub shadow_offset: f32,
}

impl ControlLensOptics {
    /// Hero slider thumb optics (`sliderOptics` in `physics.ts`).
    pub const SLIDER: Self = Self {
        unit: 0.32,
        rest_height: 76.0,
        corner_radius: 126.0,
        bevel_width: 62.0,
        refraction: 37.0,
        rest_refraction: 6.0,
        magnification: 0.0,
        dispersion: 0.12,
        blur_center: 0.35,
        blur_edge: 2.2,
        frost_at_rest: 1.0,
        rim_intensity: 0.55,
        top_reflection: 0.30,
        inner_shading: 0.10,
        caustic_strength: 0.08,
        shadow_opacity: 0.12,
        shadow_softness: 34.0,
        shadow_offset: 22.0,
    };

    /// Switch toggle knob optics (frosted pill morphing to clear lens on press).
    pub const SWITCH: Self = Self {
        unit: 0.28,
        rest_height: 82.0,
        corner_radius: 120.0,
        bevel_width: 58.0,
        refraction: 32.0,
        rest_refraction: 4.0,
        frost_at_rest: 1.0,
        ..Self::SLIDER
    };

    /// Checkbox clear glass cap optics.
    pub const CHECKBOX: Self = Self {
        unit: 0.26,
        rest_height: 88.0,
        corner_radius: 36.0,
        bevel_width: 44.0,
        refraction: 24.0,
        rest_refraction: 6.0,
        frost_at_rest: 0.0,
        ..Self::SLIDER
    };
}

/// `Copy` controller driving `control_lens.wgsl` at 120fps on the native UI/GPU thread.
#[derive(Clone, Copy)]
pub struct ControlLensController {
    /// Lens center X (design units).
    pub cx: AnimatedValue,
    /// Lens center Y (design units).
    pub cy: AnimatedValue,
    /// Lens half-width (design units).
    pub hx: AnimatedValue,
    /// Lens half-height (design units).
    pub hy: AnimatedValue,
    /// Hover/drag X wobble scale.
    pub stretch_x: AnimatedValue,
    /// Hover/drag Y wobble scale.
    pub stretch_y: AnimatedValue,
    /// Velocity lag refraction shift (design units).
    pub shift_x: AnimatedValue,
    /// Rest-to-pressed lens morph (`0.0` resting -> `1.0` expanded clear lens).
    pub press: AnimatedValue,
    /// Pointer `LIGHT` relative X (design units).
    pub light_x: AnimatedValue,
    /// Pointer `LIGHT` relative Y (design units).
    pub light_y: AnimatedValue,
    /// Pointer `LIGHT` radius (design units).
    pub light_r: AnimatedValue,
    /// Pointer `LIGHT` intensity.
    pub light_amount: AnimatedValue,
    /// Cursor rim direction X.
    pub light_dir_x: AnimatedValue,
    /// Cursor rim direction Y.
    pub light_dir_y: AnimatedValue,
    /// Cursor rim blend (`0..1`).
    pub light_mix: AnimatedValue,
    /// Visibility multiplier (`1.0` shown, `0.0` hidden).
    pub lens_on: AnimatedValue,
}

impl ControlLensController {
    /// Creates a new lens controller centered at `(cx_du, cy_du)` with half-size `(hx_du, hy_du)`.
    pub fn new(cx_du: f32, cy_du: f32, hx_du: f32, hy_du: f32) -> Self {
        Self {
            cx: animated_value(cx_du),
            cy: animated_value(cy_du),
            hx: animated_value(hx_du),
            hy: animated_value(hy_du),
            stretch_x: animated_value(1.0),
            stretch_y: animated_value(1.0),
            shift_x: animated_value(0.0),
            press: animated_value(0.0),
            light_x: animated_value(0.0),
            light_y: animated_value(0.0),
            light_r: animated_value(120.0),
            light_amount: animated_value(0.0),
            light_dir_x: animated_value(0.0),
            light_dir_y: animated_value(-1.0),
            light_mix: animated_value(0.0),
            lens_on: animated_value(1.0),
        }
    }

    /// Animates the rest-to-pressed lens morph and pointer light.
    pub fn set_pressed(
        &self,
        pressed: bool,
        is_dark: bool,
        rest_half: (f32, f32),
        lens_half: (f32, f32),
    ) {
        let target_p = if pressed { 1.0 } else { 0.0 };
        let (hx, hy) = if pressed { lens_half } else { rest_half };
        animate_spring(&self.press, target_p, PRESS);
        animate_spring(&self.hx, hx, PRESS);
        animate_spring(&self.hy, hy, PRESS);
        if pressed {
            let strength = if is_dark { 0.16 } else { 0.30 };
            animate_spring(&self.light_amount, strength, LIGHT_RISE);
        } else {
            animate_spring(&self.light_amount, 0.0, LIGHT_FADE);
        }
    }

    /// Triggers out-of-phase liquid wobble on hover.
    pub fn set_hovered(&self, hovered: bool) {
        let (sx, sy) = if hovered { (1.05, 1.04) } else { (1.0, 1.0) };
        animate_spring(&self.stretch_x, sx, HOVER_X);
        animate_spring(&self.stretch_y, sy, HOVER_Y);
    }

    /// Springs the lens center X toward `cx_du` (`DRAG` when dragging, `PRESS` otherwise).
    pub fn move_x(&self, cx_du: f32, dragging: bool) {
        animate_spring(&self.cx, cx_du, if dragging { DRAG } else { PRESS });
    }
}

fn bind_lens_animated(layer: ShaderView, ctrl: ControlLensController) -> ShaderView {
    layer
        .uniform("cx", &ctrl.cx)
        .uniform("cy", &ctrl.cy)
        .uniform("hx", &ctrl.hx)
        .uniform("hy", &ctrl.hy)
        .uniform("stretch_x", &ctrl.stretch_x)
        .uniform("stretch_y", &ctrl.stretch_y)
        .uniform("shift_x", &ctrl.shift_x)
        .uniform("press", &ctrl.press)
        .uniform("light_x", &ctrl.light_x)
        .uniform("light_y", &ctrl.light_y)
        .uniform("light_r", &ctrl.light_r)
        .uniform("light_amount", &ctrl.light_amount)
        .uniform("light_dir_x", &ctrl.light_dir_x)
        .uniform("light_dir_y", &ctrl.light_dir_y)
        .uniform("light_mix", &ctrl.light_mix)
        .uniform("lens_on", &ctrl.lens_on)
}

fn bind_lens_optics(layer: ShaderView, optics: ControlLensOptics) -> ShaderView {
    layer
        .uniform(
            "geom",
            [
                optics.unit,
                optics.rest_height,
                optics.corner_radius,
                optics.bevel_width,
            ],
        )
        .uniform(
            "optics",
            [
                optics.refraction,
                optics.rest_refraction,
                optics.magnification,
                optics.dispersion,
            ],
        )
        .uniform(
            "blur_frost",
            [
                optics.blur_center,
                optics.blur_edge,
                optics.frost_at_rest,
                optics.rim_intensity,
            ],
        )
        .uniform(
            "shading",
            [
                optics.top_reflection,
                optics.inner_shading,
                optics.caustic_strength,
                optics.shadow_opacity,
            ],
        )
        .uniform(
            "shadow_geom",
            [optics.shadow_softness, optics.shadow_offset, 0.0, 0.0],
        )
        .uniform("surface_rgb", move || {
            let [r, g, b] = control_surface_rgb(dark());
            [r, g, b, 1.0]
        })
        .uniform("frost_center_rgb", move || {
            let [r, g, b] = control_frost_center_rgb(dark());
            [r, g, b, 1.0]
        })
        .uniform("frost_edge_rgb", move || {
            let [r, g, b] = control_frost_edge_rgb(dark());
            [r, g, b, 1.0]
        })
}

/// Mounts the negative-inset `control_lens.wgsl` shader underlay for Slider, Switch, or Checkbox.
pub fn control_lens_underlay(
    ctrl: ControlLensController,
    optics: ControlLensOptics,
    pad: f32,
    ready: Signal<bool>,
) -> AnyElement {
    when(
        move || shaders_available() && control_lens_shader().is_some(),
        move || {
            let Some(program) = control_lens_shader() else {
                return view().into_element();
            };
            let inset = px(-pad);
            let base = shader()
                .source(program)
                .absolute()
                .top(inset)
                .right(inset)
                .bottom(inset)
                .left(inset)
                .pointer_events(PointerEvents::None)
                .on_ready(move || ready.set(true))
                .on_error(move |_: &nsh_core::element::ShaderErrorEvent| ready.set(false));
            let base = bind_lens_animated(base, ctrl);
            bind_lens_optics(base, optics).into_element()
        },
    )
    .into_element()
}
