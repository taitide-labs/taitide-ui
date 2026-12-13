use nsh_core::shader::{MAX_UNIFORM_BYTES, Shader, ShaderInput, UniformType};

use super::*;

fn assert_uniform(shader: &Shader, name: &str, expected: UniformType) {
    let field = shader
        .uniforms()
        .iter()
        .find(|f| &*f.name == name)
        .unwrap_or_else(|| panic!("missing uniform `{name}` in shader"));
    assert_eq!(field.ty, expected, "uniform `{name}` type mismatch");
}

fn assert_common(shader: &Shader, expected_inputs: &[ShaderInput]) {
    assert!(
        !shader.animated(),
        "shader must not read nsh.time (free at rest)"
    );
    assert!(shader.uniform_size() > 0);
    assert!(shader.uniform_size() <= MAX_UNIFORM_BYTES);
    assert_eq!(shader.uniform_size() % 16, 0);
    let actual: Vec<ShaderInput> = shader.inputs().iter().collect();
    assert_eq!(actual, expected_inputs);
}

#[test]
fn liquid_glass_wgsl_compiles_and_reflects() {
    let shader = Shader::compile(LIQUID_GLASS_WGSL).expect("liquid_glass.wgsl compiles");
    assert_common(&shader, &[ShaderInput::Backdrop]);
    for name in [
        "cx",
        "cy",
        "hx",
        "hy",
        "stretch_x",
        "stretch_y",
        "body_x",
        "unit",
        "drop_x",
        "drop_r",
        "drop_k",
        "drop_count",
        "blob_x",
        "blob_y",
        "blob_hx",
        "blob_hy",
        "blob_r",
        "blob_k",
        "blob_neck_x",
        "blob_neck_w",
        "glow_x",
        "glow_y",
        "glow_r",
        "glow_amount",
        "light_x",
        "light_y",
        "light_r",
        "light_amount",
        "light_dir_x",
        "light_dir_y",
        "light_mix",
        "frost",
        "outline_width",
    ] {
        assert_uniform(&shader, name, UniformType::F32);
    }
    for name in [
        "corners",
        "optics0",
        "optics1",
        "optics2",
        "lighting0",
        "lighting1",
        "shadow0",
        "mirror0",
        "mirror1",
        "halo0",
        "room0",
        "surface_rgb",
        "tint_rgb",
        "border_rgb",
        "outline_rgba",
    ] {
        assert_uniform(&shader, name, UniformType::Vec4);
    }
    assert_uniform(&shader, "drops", UniformType::Vec4Array(4));
    assert!(liquid_glass_shader().is_some());
}

#[test]
fn control_lens_wgsl_compiles_and_reflects() {
    let shader = Shader::compile(CONTROL_LENS_WGSL).expect("control_lens.wgsl compiles");
    assert_common(&shader, &[ShaderInput::Backdrop]);
    for name in [
        "cx",
        "cy",
        "hx",
        "hy",
        "stretch_x",
        "stretch_y",
        "shift_x",
        "press",
        "light_x",
        "light_y",
        "light_r",
        "light_amount",
        "light_dir_x",
        "light_dir_y",
        "light_mix",
        "lens_on",
    ] {
        assert_uniform(&shader, name, UniformType::F32);
    }
    for name in [
        "geom",
        "optics",
        "blur_frost",
        "shading",
        "shadow_geom",
        "surface_rgb",
        "frost_center_rgb",
        "frost_edge_rgb",
    ] {
        assert_uniform(&shader, name, UniformType::Vec4);
    }
    assert!(control_lens_shader().is_some());
}

#[test]
fn theme_band_sweep_wgsl_compiles_and_reflects() {
    let shader = Shader::compile(THEME_BAND_SWEEP_WGSL).expect("theme_band_sweep.wgsl compiles");
    assert_common(&shader, &[ShaderInput::From, ShaderInput::To]);
    assert_uniform(&shader, "origin", UniformType::Vec2);
    for name in [
        "duration_s",
        "gather_s",
        "hue_seed",
        "dusk",
        "tight",
        "curve",
    ] {
        assert_uniform(&shader, name, UniformType::F32);
    }
    for name in ["pal_a", "pal_b", "pal_c", "pal_d"] {
        assert_uniform(&shader, name, UniformType::Vec4);
    }
    assert!(theme_band_sweep_shader().is_some());
}

#[test]
fn distortion_wave_sweep_wgsl_compiles_and_reflects() {
    let shader =
        Shader::compile(DISTORTION_WAVE_SWEEP_WGSL).expect("distortion_wave_sweep.wgsl compiles");
    assert_common(&shader, &[ShaderInput::From, ShaderInput::To]);
    for name in [
        "source_rect",
        "config0",
        "timing0",
        "lens0",
        "blur0",
        "band0",
        "rim0",
        "meta0",
        "ahead_lab",
        "behind_lab",
    ] {
        assert_uniform(&shader, name, UniformType::Vec4);
    }
    assert_uniform(&shader, "palette", UniformType::Vec4Array(7));
    assert!(distortion_wave_sweep_shader().is_some());
}

#[test]
fn gather_ripple_wgsl_compiles_and_reflects() {
    let shader = Shader::compile(GATHER_RIPPLE_WGSL).expect("gather_ripple.wgsl compiles");
    assert_common(&shader, &[ShaderInput::From, ShaderInput::To]);
    assert_uniform(&shader, "origin", UniformType::Vec2);
    for name in [
        "duration_s",
        "span",
        "gather_in_s",
        "release_s",
        "run_s",
        "haze_px",
        "crest_px",
        "trough_px",
        "wake_px",
        "split_px",
    ] {
        assert_uniform(&shader, name, UniformType::F32);
    }
    assert!(gather_ripple_shader().is_some());
}
