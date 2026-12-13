use std::fmt::Write as _;

use nsh_core::shader::Shader;
use taitide_shared::shaders::ALL_SHADER_ASSETS;
use taitide_shared::tokens::{
    background_rgb, control_frost_center_rgb, control_frost_edge_rgb, control_surface_rgb,
    foreground_rgb, relative_luminance, rgb_to_oklab, stage_rgb, surface_rgb,
};

fn format_rgb([r, g, b]: [f32; 3]) -> String {
    let [ok_l, _, _] = rgb_to_oklab([r, g, b]);
    format!(
        "[{r:.4}, {g:.4}, {b:.4}] (L_rel={:.4}, L_oklab={ok_l:.4})",
        relative_luminance([r, g, b])
    )
}

#[test]
fn snapshot_wgsl_shader_reflection_contracts() -> Result<(), String> {
    let mut report = String::new();
    for asset in ALL_SHADER_ASSETS {
        let shader = Shader::compile(asset.source)
            .map_err(|err| format!("shader `{}` failed validation: {err}", asset.name))?;
        let inputs: Vec<String> = shader.inputs().iter().map(|i| format!("{i:?}")).collect();
        writeln!(
            report,
            "=== {} ===\nanimated: {}\ninputs: [{}]\nuniform_size: {} bytes\nfields:",
            asset.name,
            shader.animated(),
            inputs.join(", "),
            shader.uniform_size()
        )
        .map_err(|err| err.to_string())?;
        for field in shader.uniforms() {
            writeln!(
                report,
                "  - {:<18} offset={:<4} type={}",
                field.name,
                field.offset,
                field.ty.wgsl()
            )
            .map_err(|err| err.to_string())?;
        }
    }
    insta::assert_snapshot!("wgsl_shader_reflection_contracts", report);
    Ok(())
}

#[test]
fn snapshot_optical_and_theme_token_contracts() -> Result<(), String> {
    let mut report = String::new();
    for (mode, is_dark) in [("light", false), ("dark", true)] {
        let bg = background_rgb(is_dark);
        let surface = surface_rgb(is_dark);
        let stage = stage_rgb(is_dark);
        let fg = foreground_rgb(is_dark);
        let ctrl_surface = control_surface_rgb(is_dark);
        let ctrl_frost_center = control_frost_center_rgb(is_dark);
        let ctrl_frost_edge = control_frost_edge_rgb(is_dark);

        let fg_l = relative_luminance(fg);
        let bg_l = relative_luminance(bg);
        let surface_l = relative_luminance(surface);
        let stage_l = relative_luminance(stage);

        writeln!(report, "=== theme: {mode} ===").map_err(|err| err.to_string())?;
        writeln!(report, "background:         {}", format_rgb(bg))
            .map_err(|err| err.to_string())?;
        writeln!(report, "surface:            {}", format_rgb(surface))
            .map_err(|err| err.to_string())?;
        writeln!(report, "stage:              {}", format_rgb(stage))
            .map_err(|err| err.to_string())?;
        writeln!(report, "foreground:         {}", format_rgb(fg))
            .map_err(|err| err.to_string())?;
        writeln!(report, "control_surface:    {}", format_rgb(ctrl_surface))
            .map_err(|err| err.to_string())?;
        writeln!(
            report,
            "control_frost_ctr:  {}",
            format_rgb(ctrl_frost_center)
        )
        .map_err(|err| err.to_string())?;
        writeln!(
            report,
            "control_frost_edge: {}",
            format_rgb(ctrl_frost_edge)
        )
        .map_err(|err| err.to_string())?;
        writeln!(
            report,
            "contrast_delta_rel: fg_vs_bg={:.4}, fg_vs_surface={:.4}, fg_vs_stage={:.4}",
            (fg_l - bg_l).abs(),
            (fg_l - surface_l).abs(),
            (fg_l - stage_l).abs()
        )
        .map_err(|err| err.to_string())?;
    }
    insta::assert_snapshot!("optical_and_theme_token_contracts", report);
    Ok(())
}
