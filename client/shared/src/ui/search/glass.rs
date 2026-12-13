//! Multi-droplet `liquid_glass.wgsl` underlay for [`super::GlassSearch`].

use nsh_core::prelude::*;
use nsh_core::shader::UniformValue;

use crate::kernel::search::{MAX_SEARCH_DROPLETS, SEARCH_DROPLET_GAP_PT, SEARCH_DROPLET_SIZE_PT};
use crate::motion::{BUD_BODY, BUD_IN, BUD_OUT, SpringSpec, animate_raw_spring, animate_spring};
use crate::shaders::liquid_glass_shader;
use crate::tokens::{background_rgb, surface_rgb};
use crate::ui::glass_layer::{GlassLayerController, GlassMaterial, GlassOptics};

pub(super) const HEIGHT_PT: f32 = 48.0;
pub(super) const UNIT_PT_PER_DU: f32 = HEIGHT_PT / 120.0;
pub(super) const PAD_PT: f32 = 24.0;
pub(super) const DROPLET_SIZE_PT: f32 = SEARCH_DROPLET_SIZE_PT;
pub(super) const DROP_GAP_PT: f32 = SEARCH_DROPLET_GAP_PT;
pub(super) const MAX_DROPLETS: usize = MAX_SEARCH_DROPLETS;

pub(super) const SEARCH_OPTICS: GlassOptics = GlassOptics {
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

#[derive(Clone, Copy)]
pub(super) struct DropletAnim {
    pub x_du: AnimatedValue,
    pub y_du: AnimatedValue,
    pub r_du: AnimatedValue,
    pub k_du: AnimatedValue,
    pub icon_opacity: AnimatedValue,
    pub icon_scale: AnimatedValue,
    pub btn_x: AnimatedValue,
}

impl DropletAnim {
    pub fn new() -> Self {
        Self {
            x_du: animated_value(0.0),
            y_du: animated_value(0.0),
            r_du: animated_value(0.0),
            k_du: animated_value(0.0),
            icon_opacity: animated_value(0.0),
            icon_scale: animated_value(0.4),
            btn_x: animated_value(0.0),
        }
    }

    fn to_uniform(self) -> UniformValue {
        let id_of = |v: &AnimatedValue| {
            let id = AnimatedRef::from(*v).id();
            if id != 0 {
                UniformValue::Animated(id)
            } else {
                UniformValue::Number(0.0)
            }
        };
        UniformValue::List(vec![
            id_of(&self.x_du),
            id_of(&self.y_du),
            id_of(&self.r_du),
            id_of(&self.k_du),
        ])
    }
}

pub(super) fn animate_droplets(
    ctrl: GlassLayerController,
    droplets: &[DropletAnim; MAX_DROPLETS],
    drop_count: AnimatedValue,
    apart: bool,
    count: usize,
    host_w: f32,
) {
    let active_count = count.min(MAX_DROPLETS);
    let pitch_pt = DROPLET_SIZE_PT + DROP_GAP_PT;
    let room_pt = active_count as f32 * pitch_pt;
    let body_hx = if apart && active_count > 0 {
        ((host_w - room_pt) * 0.5).max(48.0)
    } else {
        host_w * 0.5
    };
    let body_x_du = if apart && active_count > 0 {
        -(room_pt * 0.5) / UNIT_PT_PER_DU
    } else {
        0.0
    };

    animate_spring(&ctrl.hx, body_hx, BUD_BODY);
    animate_spring(&ctrl.body_x, body_x_du, BUD_BODY);
    drop_count.set(if active_count > 0 {
        active_count as f32
    } else {
        0.0
    });

    let spec = if apart { BUD_OUT } else { BUD_IN };
    let rest_edge_du = (host_w * 0.5 - DROPLET_SIZE_PT * 0.5) / UNIT_PT_PER_DU;
    let drop_radius_du = (DROPLET_SIZE_PT * 0.5) / UNIT_PT_PER_DU;

    for (idx, d) in droplets.iter().enumerate() {
        let from_right = active_count.saturating_sub(1).saturating_sub(idx);
        let right_pt = from_right as f32 * pitch_pt;
        let target_x_du = if apart && idx < active_count {
            (host_w * 0.5 - DROPLET_SIZE_PT * 0.5 - right_pt) / UNIT_PT_PER_DU
        } else {
            rest_edge_du
        };
        let target_r = if apart && idx < active_count {
            drop_radius_du
        } else {
            0.0
        };
        let target_k = if apart && idx < active_count {
            22.0
        } else {
            0.0
        };
        let target_btn_x = if apart && idx < active_count {
            0.0
        } else {
            right_pt
        };

        animate_spring(&d.x_du, target_x_du, spec);
        d.y_du.set(0.0);
        animate_spring(&d.r_du, target_r, spec);
        animate_spring(&d.k_du, target_k, spec);
        animate_spring(&d.btn_x, target_btn_x, spec);
        animate_spring(
            &d.icon_opacity,
            if apart && idx < active_count {
                1.0
            } else {
                0.0
            },
            spec,
        );
        animate_spring(
            &d.icon_scale,
            if apart && idx < active_count {
                1.0
            } else {
                0.4
            },
            spec,
        );
    }
}

pub(super) fn animate_host_height(
    ctrl: GlassLayerController,
    host_h: AnimatedValue,
    target_h: f32,
    opening: bool,
    quick: bool,
) {
    let (m, k, c) = match (opening, quick) {
        (true, true) => (1.0_f32, 545.0_f32, 47.0_f32),
        (false, true) => (1.0, 841.0, 58.0),
        (true, false) => (7.0, 586.0, 132.0),
        (false, false) => (4.0, 307.0, 132.0),
    };
    let zeta = (c / (2.0 * (k * m).sqrt())).max(0.05);
    let spring = Spring::from_stiffness(k / m).damping_ratio(zeta);
    animate_raw_spring(&host_h, target_h, spring);
    animate_raw_spring(&ctrl.hy, target_h * 0.5, spring);
    animate_raw_spring(&ctrl.cy, PAD_PT + target_h * 0.5, spring);
}

pub(super) fn search_glass_underlay(
    ctrl: GlassLayerController,
    droplets: [DropletAnim; MAX_DROPLETS],
    drop_count: AnimatedValue,
    material: GlassMaterial,
    ready: Signal<bool>,
) -> AnyElement {
    let _ = SpringSpec {
        omega: 1.0,
        zeta: 1.0,
    };
    when(
        move || shaders_available() && liquid_glass_shader().is_some(),
        move || build_glass_shader(ctrl, droplets, drop_count, material, ready),
    )
    .into_element()
}

fn build_glass_shader(
    ctrl: GlassLayerController,
    droplets: [DropletAnim; MAX_DROPLETS],
    drop_count: AnimatedValue,
    material: GlassMaterial,
    ready: Signal<bool>,
) -> AnyElement {
    let Some(program) = liquid_glass_shader() else {
        return view().into_element();
    };
    let pad = px(-PAD_PT);
    let drops_uniform = UniformValue::List(
        droplets
            .iter()
            .copied()
            .map(DropletAnim::to_uniform)
            .collect(),
    );
    let o = SEARCH_OPTICS;
    let textured = match material {
        GlassMaterial::Clear | GlassMaterial::Frosted => 1.0_f32,
        GlassMaterial::Tinted => 0.0_f32,
    };
    let frost_blur = match material {
        GlassMaterial::Frosted | GlassMaterial::Clear => o.frost_blur.max(8.0),
        GlassMaterial::Tinted => o.frost_blur,
    };
    let base = shader()
        .source(program)
        .absolute()
        .top(pad)
        .right(pad)
        .bottom(pad)
        .left(pad)
        .pointer_events(PointerEvents::None)
        .on_ready(move || ready.set(true))
        .on_error(move |_: &nsh_core::element::ShaderErrorEvent| ready.set(false))
        .uniform("surface_rgb", move || {
            let [r, g, b] = surface_rgb(dark());
            [r, g, b, 1.0]
        })
        .uniform("tint_rgb", move || {
            let [r, g, b] = background_rgb(dark());
            [r, g, b, 1.0]
        })
        .uniform("border_rgb", [1.0_f32, 1.0, 1.0, 1.0])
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
        .uniform("drop_count", &drop_count)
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
        .uniform("frost", &ctrl.frost);
    bind_search_optics(base, drops_uniform, o, frost_blur, textured).into_element()
}

fn bind_search_optics(
    s: ShaderView,
    drops_uniform: UniformValue,
    o: crate::ui::glass_layer::GlassOptics,
    frost_blur: f32,
    textured: f32,
) -> ShaderView {
    s.uniform("corners", [o.corner_radius; 4])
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
        .uniform("drops", drops_uniform)
}
