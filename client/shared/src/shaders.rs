//! Compiled WGSL shader registry cached once via [`OnceLock`].

use std::sync::OnceLock;

use nsh_core::shader::{Shader, ShaderError};

#[cfg(test)]
mod tests;

const LIQUID_GLASS_WGSL: &str = include_str!("shaders/liquid_glass.wgsl");
const CONTROL_LENS_WGSL: &str = include_str!("shaders/control_lens.wgsl");
const THEME_BAND_SWEEP_WGSL: &str = include_str!("shaders/theme_band_sweep.wgsl");
const DISTORTION_WAVE_SWEEP_WGSL: &str = include_str!("shaders/distortion_wave_sweep.wgsl");
const GATHER_RIPPLE_WGSL: &str = include_str!("shaders/gather_ripple.wgsl");

/// Static descriptor pairing a WGSL shader filename with its embedded source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShaderAsset {
    /// Embedded shader asset filename.
    pub name: &'static str,
    /// Raw WGSL source compiled by [`Shader::compile`].
    pub source: &'static str,
}

/// Complete registry of all WGSL shader assets shipped in `taitide-shared`.
pub const ALL_SHADER_ASSETS: &[ShaderAsset] = &[
    ShaderAsset {
        name: "liquid_glass.wgsl",
        source: LIQUID_GLASS_WGSL,
    },
    ShaderAsset {
        name: "control_lens.wgsl",
        source: CONTROL_LENS_WGSL,
    },
    ShaderAsset {
        name: "theme_band_sweep.wgsl",
        source: THEME_BAND_SWEEP_WGSL,
    },
    ShaderAsset {
        name: "distortion_wave_sweep.wgsl",
        source: DISTORTION_WAVE_SWEEP_WGSL,
    },
    ShaderAsset {
        name: "gather_ripple.wgsl",
        source: GATHER_RIPPLE_WGSL,
    },
];

static LIQUID_GLASS: OnceLock<Result<Shader, ShaderError>> = OnceLock::new();
static CONTROL_LENS: OnceLock<Result<Shader, ShaderError>> = OnceLock::new();
static THEME_BAND_SWEEP: OnceLock<Result<Shader, ShaderError>> = OnceLock::new();
static DISTORTION_WAVE_SWEEP: OnceLock<Result<Shader, ShaderError>> = OnceLock::new();
static GATHER_RIPPLE: OnceLock<Result<Shader, ShaderError>> = OnceLock::new();

fn cached(slot: &OnceLock<Result<Shader, ShaderError>>, source: &str) -> Option<Shader> {
    slot.get_or_init(|| Shader::compile(source))
        .as_ref()
        .ok()
        .cloned()
}

/// Compiled primary Liquid Glass surface shader (`liquid_glass.wgsl`).
pub fn liquid_glass_shader() -> Option<Shader> {
    cached(&LIQUID_GLASS, LIQUID_GLASS_WGSL)
}

/// Compiled Slider/Switch/Checkbox control lens shader (`control_lens.wgsl`).
pub fn control_lens_shader() -> Option<Shader> {
    cached(&CONTROL_LENS, CONTROL_LENS_WGSL)
}

/// Compiled Theme Toggle color band sweep screen transition (`theme_band_sweep.wgsl`).
pub fn theme_band_sweep_shader() -> Option<Shader> {
    cached(&THEME_BAND_SWEEP, THEME_BAND_SWEEP_WGSL)
}

/// Compiled Distortion Waves `sweepPage` screen transition (`distortion_wave_sweep.wgsl`).
pub fn distortion_wave_sweep_shader() -> Option<Shader> {
    cached(&DISTORTION_WAVE_SWEEP, DISTORTION_WAVE_SWEEP_WGSL)
}

/// Compiled Toast page-gather and ripple screen transition (`gather_ripple.wgsl`).
pub fn gather_ripple_shader() -> Option<Shader> {
    cached(&GATHER_RIPPLE, GATHER_RIPPLE_WGSL)
}
