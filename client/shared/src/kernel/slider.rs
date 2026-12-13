//! Pure math and track-containment geometry for `GlassSlider`.

/// Resting thumb half-size in design units.
pub const SLIDER_REST_HALF: (f32, f32) = (66.0, 34.0);
/// Pressed magnifying lens half-size in design units.
pub const SLIDER_LENS_HALF: (f32, f32) = (122.5, 60.0);
/// Subtle horizontal lead in design units while pressed.
pub const SLIDER_PRESS_LEAD_DU: f32 = 22.0;

/// Maps `value` into a normalized `[0.0, 1.0]` fraction over `[min, max]`.
pub fn slider_fraction(value: f64, min: f64, max: f64) -> f64 {
    if !value.is_finite() || !min.is_finite() || !max.is_finite() || max <= min {
        return 0.0;
    }
    let clamped = value.clamp(min, max);
    let span = max - min;
    let frac = if span.is_finite() && span > 0.0 {
        (clamped - min) / span
    } else {
        let half_span = max * 0.5 - min * 0.5;
        if !half_span.is_finite() || half_span <= 0.0 {
            return 0.0;
        }
        (clamped * 0.5 - min * 0.5) / half_span
    };
    if frac.is_finite() {
        frac.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Quantizes `raw` onto `[min, max]` snapped to `step` increments from `min`.
pub fn quantize_slider_value(raw: f64, min: f64, max: f64, step: f64) -> f64 {
    if !min.is_finite() || !max.is_finite() {
        return 0.0;
    }
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    let clamped = if raw.is_finite() {
        raw.clamp(lo, hi)
    } else {
        lo
    };
    if !step.is_finite() || step <= 0.0 {
        return clamped;
    }
    let k = ((clamped - lo) / step).round();
    if !k.is_finite() {
        return clamped;
    }
    let snapped = lo + k * step;
    if snapped.is_finite() {
        snapped.clamp(lo, hi)
    } else {
        clamped
    }
}

/// Computes the thumb's left offset in points strictly contained within `0.0..=(track_w - thumb_w)`.
pub fn thumb_left_pt(fraction: f64, track_width_pt: f32, thumb_width_pt: f32) -> f32 {
    if !fraction.is_finite() || !track_width_pt.is_finite() || !thumb_width_pt.is_finite() {
        return 0.0;
    }
    let max_left = (track_width_pt - thumb_width_pt).max(0.0);
    if !max_left.is_finite() || max_left <= 0.0 {
        return 0.0;
    }
    let f = fraction.clamp(0.0, 1.0) as f32;
    (f * max_left).clamp(0.0, max_left)
}

/// Computes the lens center X coordinate in design units for `control_lens.wgsl`.
pub fn slider_center_x_du(
    frac: f64,
    track_w_pt: f32,
    unit: f32,
    pressed: bool,
    pad_pt: f32,
) -> f32 {
    let safe_unit = if unit.is_finite() && unit > 0.0 {
        unit
    } else {
        0.375
    };
    let safe_w = if track_w_pt.is_finite() && track_w_pt > 0.0 {
        track_w_pt
    } else {
        1.0
    };
    let safe_frac = if frac.is_finite() {
        frac.clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let safe_pad = if pad_pt.is_finite() { pad_pt } else { 0.0 };
    let length_du = (safe_w / safe_unit).max(1.0);
    let pc = if pressed { 1.0 } else { 0.0 };
    let half_w = SLIDER_REST_HALF.0 + (SLIDER_LENS_HALF.0 - SLIDER_REST_HALF.0) * pc;
    let inset = half_w * (1.0 - 0.44 * pc);
    let raw = safe_frac * length_du - SLIDER_PRESS_LEAD_DU * pc;
    let clamped = raw.clamp(inset, (length_du - inset).max(inset));
    safe_pad / safe_unit + clamped
}
