//! Semantic color, surface, border, radius, and typography tokens matching `theme.json`.

use nsh_base::theme;
use nsh_core::prelude::*;

/// Tile corner radius in points (`border-radius: 28px`).
pub const RADIUS_TILE: Points = px(28.0);

/// Card corner radius in points.
pub const RADIUS_CARD: Points = px(20.0);

/// Standard control corner radius in points.
pub const RADIUS_CONTROL: Points = px(12.0);

/// Pill corner radius in points.
pub const RADIUS_PILL: Points = px(9999.0);

/// Hairline frame border width in points.
pub const BORDER_HAIRLINE: Points = px(1.0);

/// Resolves a named token from `theme.json` with a light/dark hex fallback.
fn custom_token(name: &str, light_hex: u32, dark_hex: u32) -> AdaptiveColor {
    theme()
        .color(name)
        .unwrap_or_else(|| AdaptiveColor::new(rgb(light_hex), rgb(dark_hex)))
}

/// Primary page background (`#fbfbfc` / `#08090a`).
pub fn background() -> AdaptiveColor {
    theme().background
}

/// Primary foreground ink (`#0b0b0c` / `#f4f4f5`).
pub fn foreground() -> AdaptiveColor {
    theme().foreground
}

/// Card surface color (`#ffffff` / `#0d0e10`).
pub fn card() -> AdaptiveColor {
    theme().card
}

/// Card foreground ink (`#0b0b0c` / `#f4f4f5`).
pub fn card_foreground() -> AdaptiveColor {
    theme().card_foreground
}

/// Popover surface color (`#fbfbfc` / `#08090a`).
pub fn popover() -> AdaptiveColor {
    theme().popover
}

/// Popover foreground ink (`#0b0b0c` / `#f4f4f5`).
pub fn popover_foreground() -> AdaptiveColor {
    theme().popover_foreground
}

/// Primary accent surface (`#0b0b0c` / `#f4f4f5`).
pub fn primary() -> AdaptiveColor {
    theme().primary
}

/// Text on primary surface (`#fbfbfc` / `#08090a`).
pub fn primary_foreground() -> AdaptiveColor {
    theme().primary_foreground
}

/// Secondary surface (`#f3f3f5` / `#131416`).
pub fn secondary() -> AdaptiveColor {
    theme().secondary
}

/// Secondary foreground (`#0b0b0c` / `#f4f4f5`).
pub fn secondary_foreground() -> AdaptiveColor {
    theme().secondary_foreground
}

/// Muted surface (`#f3f3f5` / `#131416`).
pub fn muted() -> AdaptiveColor {
    theme().muted
}

/// Muted foreground (`#66666e` / `#8e8f98`).
pub fn muted_foreground() -> AdaptiveColor {
    theme().muted_foreground
}

/// Accent hover fill (`#f3f3f5` / `#131416`).
pub fn accent() -> AdaptiveColor {
    theme().accent
}

/// Accent foreground (`#0b0b0c` / `#f4f4f5`).
pub fn accent_foreground() -> AdaptiveColor {
    theme().accent_foreground
}

/// Destructive semantic color (`#b4234a` / `#f58aa6`).
pub fn destructive() -> AdaptiveColor {
    theme().destructive
}

/// Standard hairline border (`#e7e7ea` / `#1d1e22`).
pub fn border() -> AdaptiveColor {
    theme().border
}

/// Input border (`#d9d9de` / `#2a2b30`).
pub fn input_border() -> AdaptiveColor {
    theme().input
}

/// Focus ring color (`#2788f5` / `#3291ff`).
pub fn ring() -> AdaptiveColor {
    theme().ring
}

/// Faint auxiliary ink (`#6e6e75` / `#7c7d85`).
pub fn faint() -> AdaptiveColor {
    custom_token("faint", 0x6e6e75, 0x7c7d85)
}

/// Demo tile stage surface (`#ececee` / `#121315`).
pub fn stage() -> AdaptiveColor {
    custom_token("stage", 0xececee, 0x121315)
}

/// Inline code background (`#f6f6f7` / `#0d0e10`).
pub fn code_bg() -> AdaptiveColor {
    custom_token("code", 0xf6f6f7, 0x0d0e10)
}

/// Elevated glass host surface (`#ffffff` / `#0d0e10`).
pub fn surface() -> AdaptiveColor {
    custom_token("surface", 0xffffff, 0x0d0e10)
}

/// Brand blue accent (`#3291ff` / `#3291ff`).
pub fn brand() -> AdaptiveColor {
    custom_token("brand", 0x3291ff, 0x3291ff)
}

/// Emphasized border (`#d9d9de` / `#2c2d32`).
pub fn border_strong() -> AdaptiveColor {
    custom_token("border-strong", 0xd9d9de, 0x2c2d32)
}

/// Structural rail line (`#e8eaef` / `#1b1d23`).
pub fn rail() -> AdaptiveColor {
    custom_token("rail", 0xe8eaef, 0x1b1d23)
}

/// Rivet intersection node (`#cbd0da` / `#3a3f4c`).
pub fn node() -> AdaptiveColor {
    custom_token("node", 0xcbd0da, 0x3a3f4c)
}

/// Status token for additions (`#007044` / `#4fd6a0`).
pub fn kind_new() -> AdaptiveColor {
    custom_token("kind-new", 0x007044, 0x4fd6a0)
}

/// Status token for improvements (`#1b5bcc` / `#7cb0ff`).
pub fn kind_improved() -> AdaptiveColor {
    custom_token("kind-improved", 0x1b5bcc, 0x7cb0ff)
}

/// Status token for fixes (`#954f00` / `#f2c27b`).
pub fn kind_fixed() -> AdaptiveColor {
    custom_token("kind-fixed", 0x954f00, 0xf2c27b)
}

/// Status token for removals (`#b4234a` / `#f58aa6`).
pub fn kind_removed() -> AdaptiveColor {
    custom_token("kind-removed", 0xb4234a, 0xf58aa6)
}

/// Converts a 24-bit sRGB hex literal (`0xRRGGBB`) to normalized `[r, g, b]` in `0.0..=1.0`.
pub fn hex_rgb(hex: u32) -> [f32; 3] {
    [
        ((hex >> 16) & 0xff) as f32 / 255.0,
        ((hex >> 8) & 0xff) as f32 / 255.0,
        (hex & 0xff) as f32 / 255.0,
    ]
}

/// Converts normalized sRGB `[r, g, b]` in `0.0..=1.0` to perceptual OKLab `[L, a, b]`.
pub fn rgb_to_oklab(srgb: [f32; 3]) -> [f32; 3] {
    let to_lin = |x: f32| {
        if x <= 0.040_45 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    let [sr, sg, sb] = srgb;
    let r = to_lin(sr);
    let g = to_lin(sg);
    let b = to_lin(sb);
    let l = (0.412_221_47 * r + 0.536_332_54 * g + 0.051_445_99 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_84 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_05 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_04 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// Primary foreground ink RGB (`#0b0b0c` light / `#f4f4f5` dark).
pub fn foreground_rgb(is_dark: bool) -> [f32; 3] {
    if is_dark {
        hex_rgb(0xf4f4f5)
    } else {
        hex_rgb(0x0b0b0c)
    }
}

/// Computes WCAG 2.1 relative luminance (`0.0..=1.0`) for normalized sRGB `[r, g, b]`.
pub fn relative_luminance([r, g, b]: [f32; 3]) -> f32 {
    let to_lin = |x: f32| {
        let c = x.clamp(0.0, 1.0);
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * to_lin(r) + 0.7152 * to_lin(g) + 0.0722 * to_lin(b)
}

/// Tile stage surface RGB for `liquid_glass.wgsl` (`#ececee` light / `#121315` dark).
pub fn stage_rgb(is_dark: bool) -> [f32; 3] {
    if is_dark {
        hex_rgb(0x121315)
    } else {
        hex_rgb(0xececee)
    }
}

/// Page background RGB (`#fbfbfc` light / `#08090a` dark).
pub fn background_rgb(is_dark: bool) -> [f32; 3] {
    if is_dark {
        hex_rgb(0x08090a)
    } else {
        hex_rgb(0xfbfbfc)
    }
}

/// Elevated surface RGB (`#ffffff` light / `#0d0e10` dark).
pub fn surface_rgb(is_dark: bool) -> [f32; 3] {
    if is_dark {
        hex_rgb(0x0d0e10)
    } else {
        hex_rgb(0xffffff)
    }
}

/// Control stage backdrop RGB for `control_lens.wgsl` (`#dedfe2` light / `#17181c` dark).
pub fn control_surface_rgb(is_dark: bool) -> [f32; 3] {
    if is_dark {
        hex_rgb(0x17181c)
    } else {
        hex_rgb(0xdedfe2)
    }
}

/// Control resting frosted center tint (`#f9fafc` light / `#ffffff` dark).
pub fn control_frost_center_rgb(is_dark: bool) -> [f32; 3] {
    if is_dark {
        hex_rgb(0xffffff)
    } else {
        hex_rgb(0xf9fafc)
    }
}

/// Control resting frosted edge tint (`#e2e4e9` light / `#e8eaef` dark).
pub fn control_frost_edge_rgb(is_dark: bool) -> [f32; 3] {
    if is_dark {
        hex_rgb(0xe8eaef)
    } else {
        hex_rgb(0xe2e4e9)
    }
}

/// Micro typography scale (`10pt`, `12pt` line height).
pub fn text_micro<E: Styled>(el: E) -> E {
    el.text_size(px(10.0)).line_height(px(12.0))
}

/// Caption typography scale (`12pt`, `16pt` line height).
pub fn text_caption<E: Styled>(el: E) -> E {
    el.text_size(px(12.0)).line_height(px(16.0))
}

/// Compact UI label scale (`13pt`, `18pt` line height).
pub fn text_ui<E: Styled>(el: E) -> E {
    el.text_size(px(13.0)).line_height(px(18.0))
}

/// Secondary body typography scale (`14pt`, `20pt` line height).
pub fn text_body_sm<E: Styled>(el: E) -> E {
    el.text_size(px(14.0)).line_height(px(20.0))
}

/// Standard body typography scale (`15pt`, `24pt` line height).
pub fn text_body<E: Styled>(el: E) -> E {
    el.text_size(px(15.0)).line_height(px(24.0))
}

/// Article lead paragraph scale (`17pt`, `27pt` line height).
pub fn text_lead<E: Styled>(el: E) -> E {
    el.text_size(px(17.0)).line_height(px(27.0))
}

/// Section title scale (`24pt`, `30pt` line height, semibold).
pub fn text_title<E: Styled>(el: E) -> E {
    el.text_size(px(24.0))
        .line_height(px(30.0))
        .font_weight(FontWeight::SEMIBOLD)
}
