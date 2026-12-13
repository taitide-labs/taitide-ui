//! Root nested `shader_transition()` controller for Theme Band Sweep, Distortion Waves, and Toast Gather.

use std::time::Duration;

use nsh_core::prelude::*;
use nsh_core::shader::{TransitionKey, UniformValue};

use crate::shaders::{distortion_wave_sweep_shader, gather_ripple_shader, theme_band_sweep_shader};
use crate::tokens::{hex_rgb, rgb_to_oklab};

const THEME_TRANSITION_DURATION: Duration = Duration::from_millis(2200);
const THEME_DURATION_SECS: f32 = 2.2;
const WAVE_TRANSITION_DURATION: Duration = Duration::from_millis(1200);
const WAVE_DURATION_SECS: f32 = 1.2;
const GATHER_TRANSITION_DURATION: Duration = Duration::from_millis(900);
const GATHER_DURATION_SECS: f32 = 0.9;
const BACKDROP_SETTLE_DELAY: Duration = Duration::from_millis(2280);

/// Origin direction for [`WaveSweepConfig`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SweepFrom {
    /// Sweeps down from the top edge.
    #[default]
    Top,
    /// Sweeps up from the bottom edge.
    Bottom,
    /// Sweeps right from the left edge.
    Left,
    /// Sweeps left from the right edge.
    Right,
    /// Expands radially as a ring from the pressed control.
    Center,
}

/// Built-in Distortion Waves palettes matching `glass-wave-model.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WavePalette {
    /// Multi-hue rainbow palette.
    #[default]
    Colorful,
    /// Emerald/lime success palette (`Paid` / center wave default).
    Green,
    /// Blue/cyan ocean palette (ActionButton completion wave).
    Ocean,
    /// Warm amber/rose sunset palette.
    Sunset,
    /// Neutral monochrome palette.
    Mono,
}

/// Configuration for [`SweepController::trigger_wave_sweep`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaveSweepConfig {
    /// Source rectangle `(x, y, width, height)` in window points.
    pub source_rect: [f32; 4],
    /// Origin direction or radial ring.
    pub from: SweepFrom,
    /// Color palette for the wave front and edges.
    pub palette: WavePalette,
    /// True when the page content stays identical on both sides of the wave.
    pub same_screen: bool,
}

impl Default for WaveSweepConfig {
    fn default() -> Self {
        Self {
            source_rect: [620.0, 420.0, 140.0, 44.0],
            from: SweepFrom::Center,
            palette: WavePalette::Ocean,
            same_screen: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ThemeParams {
    to_dark: bool,
    origin: [f32; 2],
    hue_seed: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct WaveParams {
    config: WaveSweepConfig,
    is_light: bool,
}

/// `Copy` context handle driving the nested root `shader_transition()` wrappers.
#[derive(Clone, Copy)]
pub struct SweepController {
    theme_params: Signal<ThemeParams>,
    wave_params: Signal<WaveParams>,
    gather_origin: Signal<[f32; 2]>,
    theme_seq: Signal<u64>,
    wave_seq: Signal<u64>,
    gather_seq: Signal<u64>,
    backdrop_epoch: Signal<u64>,
    dark_mode: Signal<bool>,
}

impl SweepController {
    /// Reads the current dark-mode signal (reactive).
    pub fn is_dark(&self) -> bool {
        self.dark_mode.get()
    }

    /// Returns the reactive epoch bumped once a theme transition finishes unmasking children.
    pub fn backdrop_epoch(&self) -> Signal<u64> {
        self.backdrop_epoch
    }

    /// Triggers the glimm-style theme band sweep and updates the NSH color scheme in one batch.
    pub fn trigger_theme_sweep(&self, to_dark: bool, origin: (f32, f32)) {
        let appearance = if to_dark {
            Appearance::Dark
        } else {
            Appearance::Light
        };
        if reduce_motion() || !shaders_available() || theme_band_sweep_shader().is_none() {
            batch(|| {
                self.dark_mode.set(to_dark);
                set_color_scheme(appearance);
            });
            return;
        }
        let hue_seed = ((self.theme_seq.get_untracked() % 7) as f32) * 0.055;
        let params = ThemeParams {
            to_dark,
            origin: [origin.0, origin.1],
            hue_seed,
        };
        let next_seq = self.theme_seq.get_untracked().wrapping_add(1);
        batch(|| {
            self.theme_params.set(params);
            self.dark_mode.set(to_dark);
            set_color_scheme(appearance);
            self.theme_seq.set(next_seq);
        });
        let epoch = self.backdrop_epoch;
        let theme_seq = self.theme_seq;
        drop(set_timeout(BACKDROP_SETTLE_DELAY, move || {
            if theme_seq.get_untracked() == next_seq {
                epoch.update(|n| *n = n.wrapping_add(1));
            }
        }));
    }

    /// Triggers a Distortion Waves full-screen sweep around `on_swap`.
    pub fn trigger_wave_sweep(&self, config: WaveSweepConfig, on_swap: impl FnOnce() + 'static) {
        if reduce_motion() || !shaders_available() || distortion_wave_sweep_shader().is_none() {
            on_swap();
            return;
        }
        let params = WaveParams {
            config,
            is_light: !self.dark_mode.get_untracked(),
        };
        batch(|| {
            self.wave_params.set(params);
            on_swap();
            self.wave_seq.update(|k| *k = k.wrapping_add(1));
        });
    }

    /// Triggers the Toast page-gather lean and outward ripple toward `origin`.
    pub fn trigger_gather_ripple(&self, origin: (f32, f32)) {
        if reduce_motion() || !shaders_available() || gather_ripple_shader().is_none() {
            return;
        }
        let pt = [origin.0, origin.1];
        batch(|| {
            self.gather_origin.set(pt);
            self.gather_seq.update(|k| *k = k.wrapping_add(1));
        });
    }
}

/// Reads the [`SweepController`] provided by [`sweep_root`].
pub fn use_sweep() -> Option<SweepController> {
    use_context::<SweepController>()
}

struct PaletteLab {
    stops: Vec<UniformValue>,
    ahead: [f32; 4],
    behind: [f32; 4],
}

fn palette_hex(palette: WavePalette, is_light: bool) -> ([u32; 7], u32, u32) {
    match (palette, is_light) {
        (WavePalette::Colorful, false) => (
            [
                0xffc915, 0x7ec4ff, 0xb428e6, 0xeb64a0, 0xffb07a, 0x9aa0ff, 0x7fd9ee,
            ],
            0xff7ab6,
            0x5abeff,
        ),
        (WavePalette::Colorful, true) => (
            [
                0xffba00, 0x46a0ff, 0xb428e6, 0xeb5a96, 0xff8c50, 0x786eff, 0x28bedc,
            ],
            0xeb5a96,
            0x46a0ff,
        ),
        (WavePalette::Green, false) => (
            [
                0x35ba00, 0x8ceb5a, 0x00c46e, 0xbefa82, 0x28a03c, 0x6ee1a0, 0x5ad228,
            ],
            0xc4ff78,
            0x009646,
        ),
        (WavePalette::Green, true) => (
            [
                0x35ba00, 0x28a03c, 0x00c46e, 0x5ad228, 0x009646, 0x3cc878, 0x46b414,
            ],
            0x35ba00,
            0x009646,
        ),
        (WavePalette::Ocean, false) => (
            [
                0x2878ff, 0x5ac8ff, 0x1450c8, 0x78e6f0, 0x3c96ff, 0x96b4ff, 0x00b4dc,
            ],
            0x96e6ff,
            0x1e46dc,
        ),
        (WavePalette::Ocean, true) => (
            [
                0x2878ff, 0x1450c8, 0x3c96ff, 0x008cdc, 0x1e46dc, 0x5a82ff, 0x00a0e6,
            ],
            0x3c96ff,
            0x1e46dc,
        ),
        (WavePalette::Sunset, false) => (
            [
                0xff8c3c, 0xff5a78, 0xffc850, 0xf0465a, 0xffaa78, 0xdc5ac8, 0xff7850,
            ],
            0xffdc78,
            0xc83ca0,
        ),
        (WavePalette::Sunset, true) => (
            [
                0xff8c3c, 0xff5a78, 0xf09628, 0xf0465a, 0xff7850, 0xdc5ac8, 0xeb643c,
            ],
            0xff8c3c,
            0xc83ca0,
        ),
        (WavePalette::Mono, false) => (
            [
                0xf0f0f5, 0xc8cdd7, 0xffffff, 0xaaafbe, 0xe1e4eb, 0xbec3cd, 0xf5f5fa,
            ],
            0xffffff,
            0xa0a5b4,
        ),
        (WavePalette::Mono, true) => (
            [
                0x969aa2, 0x787c86, 0xafb2ba, 0x696d76, 0x8c9098, 0xa5a8b0, 0x80848c,
            ],
            0xafb2ba,
            0x646870,
        ),
    }
}

fn build_palette_lab(palette: WavePalette, is_light: bool) -> PaletteLab {
    let (stops_hex, ahead_hex, behind_hex) = palette_hex(palette, is_light);
    let to_vec4 = |hex: u32| {
        let [l, a, b] = rgb_to_oklab(hex_rgb(hex));
        [l, a, b, 0.0]
    };
    let stops = stops_hex
        .into_iter()
        .map(|h| UniformValue::from(to_vec4(h)))
        .collect();
    PaletteLab {
        stops,
        ahead: to_vec4(ahead_hex),
        behind: to_vec4(behind_hex),
    }
}

fn theme_palette(to_dark: bool) -> ([f32; 4], [f32; 4], [f32; 4], [f32; 4]) {
    if to_dark {
        (
            [0.6845, 0.4668, 0.5485, 1.1],
            [0.3523, 0.3275, 0.4449, 1.15],
            [0.5, 0.5, 0.5, 0.15],
            [0.8777, 0.2144, 0.525, 1.2],
        )
    } else {
        (
            [0.2145, 0.5587, 0.8347, 1.1],
            [0.258, 0.2285, 0.173, 1.15],
            [0.5, 0.5, 0.5, 0.15],
            [0.3511, 0.9302, 0.6401, 1.2],
        )
    }
}

fn wave_type_code(from: SweepFrom) -> (f32, f32) {
    match from {
        SweepFrom::Top => (0.0, 1.0),
        SweepFrom::Bottom => (0.0, 0.0),
        SweepFrom::Left => (1.0, 0.0),
        SweepFrom::Right => (1.0, 1.0),
        SweepFrom::Center => (2.0, 0.0),
    }
}

fn wrap_theme_transition(
    child: AnyElement,
    params: Signal<ThemeParams>,
    seq: Signal<u64>,
) -> AnyElement {
    let Some(program) = theme_band_sweep_shader() else {
        return view()
            .flex_1()
            .w_full()
            .h_full()
            .child(child)
            .into_element();
    };
    shader_transition()
        .flex_1()
        .w_full()
        .h_full()
        .source(program)
        .duration(THEME_TRANSITION_DURATION)
        .value(move || TransitionKey::from(seq.get() as f64))
        .uniform("origin", move || params.get().origin)
        .uniform("duration_s", THEME_DURATION_SECS)
        .uniform("gather_s", 0.62_f32)
        .uniform("hue_seed", move || params.get().hue_seed)
        .uniform("dusk", 0.09_f32)
        .uniform("tight", 28.0_f32)
        .uniform("curve", 0.12_f32)
        .uniform("pal_a", move || theme_palette(params.get().to_dark).0)
        .uniform("pal_b", move || theme_palette(params.get().to_dark).1)
        .uniform("pal_c", move || theme_palette(params.get().to_dark).2)
        .uniform("pal_d", move || theme_palette(params.get().to_dark).3)
        .child(child)
        .into_element()
}

fn wrap_wave_transition(
    child: AnyElement,
    params: Signal<WaveParams>,
    seq: Signal<u64>,
) -> AnyElement {
    let Some(program) = distortion_wave_sweep_shader() else {
        return view()
            .flex_1()
            .w_full()
            .h_full()
            .child(child)
            .into_element();
    };
    shader_transition()
        .flex_1()
        .w_full()
        .h_full()
        .source(program)
        .duration(WAVE_TRANSITION_DURATION)
        .value(move || TransitionKey::from(seq.get() as f64))
        .uniform("source_rect", move || params.get().config.source_rect)
        .uniform("config0", move || {
            let p = params.get();
            let (wt, mirror) = wave_type_code(p.config.from);
            [
                wt,
                mirror,
                if p.is_light { 1.0 } else { 0.0 },
                if p.config.same_screen { 1.0 } else { 0.0 },
            ]
        })
        .uniform("timing0", [WAVE_DURATION_SECS, 0.14, 1.0, 1.05])
        .uniform("lens0", [24.0_f32, 110.0, 0.55, 16.0])
        .uniform("blur0", move || {
            if params.get().is_light {
                [5.0_f32, 60.0, 96.0, 16.0]
            } else {
                [12.0_f32, 70.0, 170.0, 16.0]
            }
        })
        .uniform("band0", move || {
            let strength = if params.get().is_light { 0.55 } else { 0.85 };
            [95.0_f32, 220.0, strength, 14.0]
        })
        .uniform("rim0", move || {
            let is_light = params.get().is_light;
            [
                if is_light { 0.45 } else { 0.75 },
                220.0,
                48.0,
                if is_light { 0.5 } else { 0.85 },
            ]
        })
        .uniform("meta0", [7.0_f32, 0.25, 34.0, 0.65])
        .uniform("palette", move || {
            let p = params.get();
            build_palette_lab(p.config.palette, p.is_light).stops
        })
        .uniform("ahead_lab", move || {
            let p = params.get();
            build_palette_lab(p.config.palette, p.is_light).ahead
        })
        .uniform("behind_lab", move || {
            let p = params.get();
            build_palette_lab(p.config.palette, p.is_light).behind
        })
        .child(child)
        .into_element()
}

fn wrap_gather_transition(
    child: AnyElement,
    origin: Signal<[f32; 2]>,
    seq: Signal<u64>,
) -> AnyElement {
    let Some(program) = gather_ripple_shader() else {
        return view()
            .flex_1()
            .w_full()
            .h_full()
            .child(child)
            .into_element();
    };
    shader_transition()
        .flex_1()
        .w_full()
        .h_full()
        .source(program)
        .duration(GATHER_TRANSITION_DURATION)
        .value(move || TransitionKey::from(seq.get() as f64))
        .uniform("origin", move || origin.get())
        .uniform("duration_s", GATHER_DURATION_SECS)
        .uniform("span", 420.0_f32)
        .uniform("gather_in_s", 0.20_f32)
        .uniform("release_s", 0.15_f32)
        .uniform("run_s", 0.60_f32)
        .uniform("haze_px", 16.0_f32)
        .uniform("crest_px", 22.0_f32)
        .uniform("trough_px", 8.0_f32)
        .uniform("wake_px", 14.0_f32)
        .uniform("split_px", 2.0_f32)
        .child(child)
        .into_element()
}

/// Mounts the [`SweepController`] context and nested `shader_transition()` wrappers around `content`.
pub fn sweep_root<E: IntoElement>(content: impl FnOnce() -> E) -> impl IntoElement {
    let theme_params = signal(ThemeParams {
        to_dark: false,
        origin: [1200.0, 32.0],
        hue_seed: 0.0,
    });
    let wave_params = signal(WaveParams {
        config: WaveSweepConfig::default(),
        is_light: true,
    });
    let gather_origin = signal([1360.0_f32, 64.0]);
    let theme_seq = signal(0_u64);
    let wave_seq = signal(0_u64);
    let gather_seq = signal(0_u64);
    let backdrop_epoch = signal(0_u64);
    let dark_mode = signal(dark());

    let controller = SweepController {
        theme_params,
        wave_params,
        gather_origin,
        theme_seq,
        wave_seq,
        gather_seq,
        backdrop_epoch,
        dark_mode,
    };
    provide_context(controller);

    let child = content().into_element();
    let inner = wrap_gather_transition(child, gather_origin, gather_seq);
    let middle = wrap_wave_transition(inner, wave_params, wave_seq);
    wrap_theme_transition(middle, theme_params, theme_seq)
}
