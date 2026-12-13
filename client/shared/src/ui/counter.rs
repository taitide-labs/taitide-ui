//! Rolling numeric digit drums (`GlassCounter`), modeled after Transitions.dev Spinning Counter.
//! Each digit column owns a UI-thread [`AnimatedValue`] rolling vertically in the direction of
//! value change, supporting decimal points, thousands commas, prefixes, and suffixes.

#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::rc::Rc;

use nsh_core::prelude::*;

use crate::motion::animate_raw_spring;
use crate::tokens::{foreground, muted_foreground};

const DRUM_STIFFNESS: f32 = 220.0;
const DRUM_DAMPING_RATIO: f32 = 0.76;
const CELL_HEIGHT_RATIO: f32 = 1.18;
const DIGIT_WIDTH_RATIO: f32 = 0.62;
const REEL_COPIES: usize = 3;
const REEL_CENTER_COPY: i32 = 1;

/// Number formatting options for [`GlassCounter`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlassCounterFormat {
    /// Fixed decimal places (`None` strips trailing zeros up to 2 decimal places).
    pub decimals: Option<usize>,
    /// Inserts `,` thousands separators in the integer part.
    pub thousands_sep: bool,
    /// Optional prefix rendered before the rolling digits.
    pub prefix: SharedString,
    /// Optional suffix rendered after the rolling digits (e.g. `km`).
    pub suffix: SharedString,
}

impl Default for GlassCounterFormat {
    fn default() -> Self {
        Self {
            decimals: None,
            thousands_sep: true,
            prefix: SharedString::default(),
            suffix: SharedString::default(),
        }
    }
}

/// Formats `value` using [`GlassCounterFormat`] with thousands commas and clean decimals.
pub fn format_counter_number(value: f64, format: &GlassCounterFormat) -> String {
    if !value.is_finite() {
        return "0".to_owned();
    }
    let negative = value.is_sign_negative() && value != 0.0;
    let abs_val = value.abs();

    let raw = match format.decimals {
        Some(places) => format!("{abs_val:.places$}"),
        None => {
            let two = format!("{abs_val:.2}");
            let trimmed = two.trim_end_matches('0').trim_end_matches('.');
            trimmed.to_owned()
        }
    };

    let (int_part, frac_part) = match raw.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (raw.as_str(), None),
    };

    let grouped = if format.thousands_sep {
        insert_commas(int_part)
    } else {
        int_part.to_owned()
    };

    let mut out = String::with_capacity(grouped.len() + 8);
    if negative {
        out.push('-');
    }
    out.push_str(&grouped);
    if let Some(frac) = frac_part {
        out.push('.');
        out.push_str(frac);
    }
    out
}

fn insert_commas(digits: &str) -> String {
    let len = digits.len();
    if len <= 3 {
        return digits.to_owned();
    }
    let mut out = String::with_capacity(len + len / 3);
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn extract_digits(formatted: &str) -> Vec<u8> {
    formatted
        .bytes()
        .filter(|b| b.is_ascii_digit())
        .map(|b| b.saturating_sub(b'0'))
        .collect()
}

fn drum_spring() -> Spring {
    Spring::from_stiffness(DRUM_STIFFNESS).damping_ratio(DRUM_DAMPING_RATIO)
}

fn render_digit_column(
    digit_slot: u8,
    prev_slot: Option<u8>,
    direction: i32,
    font_size: f32,
    ink: AdaptiveColor,
) -> View {
    let cell_h = font_size * CELL_HEIGHT_RATIO;
    let cell_w = font_size * DIGIT_WIDTH_RATIO;
    let target_index = REEL_CENTER_COPY * 10 + i32::from(digit_slot);
    let target_y = -(target_index as f32) * cell_h;

    let start_y = match prev_slot {
        Some(prev) if prev != digit_slot && !reduce_motion() => {
            let delta = i32::from(digit_slot) - i32::from(prev);
            let step = if direction >= 0 {
                if delta >= 0 { delta } else { delta + 10 }
            } else if delta <= 0 {
                delta
            } else {
                delta - 10
            };
            let start_index = target_index - step;
            -(start_index as f32) * cell_h
        }
        _ => target_y,
    };

    let y = animated_value(start_y);
    if (start_y - target_y).abs() > 0.1 {
        animate_raw_spring(&y, target_y, drum_spring());
    }

    let mut strip = view().flex_col().bind_translate_y(&y);
    for _ in 0..REEL_COPIES {
        for d in 0_u8..10 {
            strip = strip.child(
                view()
                    .w(px(cell_w))
                    .h(px(cell_h))
                    .items_center()
                    .justify_center()
                    .child(
                        text(d.to_string())
                            .text_size(px(font_size))
                            .line_height(px(cell_h))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(ink),
                    ),
            );
        }
    }

    view()
        .w(px(cell_w))
        .h(px(cell_h))
        .overflow_hidden()
        .child(strip)
}

/// Rolling numeric display with per-digit spring drums.
pub struct GlassCounter {
    value: Rc<dyn Fn() -> f64>,
    follow: bool,
    format: GlassCounterFormat,
    font_size: f32,
    suffix_size: f32,
    text_color: Option<AdaptiveColor>,
    suffix_color: Option<AdaptiveColor>,
    test_id: Option<&'static str>,
}

impl GlassCounter {
    /// Creates a rolling counter bound to a reactive numeric closure or [`Signal<f64>`].
    pub fn new(value: impl Fn() -> f64 + 'static) -> Self {
        Self {
            value: Rc::new(value),
            follow: true,
            format: GlassCounterFormat::default(),
            font_size: 56.0,
            suffix_size: 24.0,
            text_color: None,
            suffix_color: None,
            test_id: None,
        }
    }

    /// Creates a rolling counter displaying a static number.
    pub fn constant(value: f64) -> Self {
        Self::new(move || value)
    }

    /// When `true` (default), rolls upward on increases and downward on decreases.
    pub fn follow(mut self, follow: bool) -> Self {
        self.follow = follow;
        self
    }

    /// Sets the complete [`GlassCounterFormat`].
    pub fn format(mut self, format: GlassCounterFormat) -> Self {
        self.format = format;
        self
    }

    /// Fixes the number of decimal places rendered.
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.format.decimals = Some(decimals);
        self
    }

    /// Enables or disables thousands comma grouping.
    pub fn thousands_sep(mut self, enabled: bool) -> Self {
        self.format.thousands_sep = enabled;
        self
    }

    /// Sets a static prefix (e.g. `$`).
    pub fn prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.format.prefix = prefix.into();
        self
    }

    /// Sets a static suffix (e.g. `km`).
    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.format.suffix = suffix.into();
        self
    }

    /// Sets the primary digit font size in points.
    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = size;
        self
    }

    /// Sets the suffix font size in points.
    pub fn suffix_size(mut self, size: f32) -> Self {
        self.suffix_size = size;
        self
    }

    /// Overrides the digit text color.
    pub fn text_color(mut self, color: AdaptiveColor) -> Self {
        self.text_color = Some(color);
        self
    }

    /// Overrides the suffix text color.
    pub fn suffix_color(mut self, color: AdaptiveColor) -> Self {
        self.suffix_color = Some(color);
        self
    }

    /// Sets a stable test identifier.
    pub fn test_id(mut self, id: &'static str) -> Self {
        self.test_id = Some(id);
        self
    }
}

type PrevCounterState = Rc<RefCell<Option<(f64, Vec<u8>)>>>;

impl IntoElement for GlassCounter {
    fn into_element(self) -> AnyElement {
        let value_fn = self.value;
        let format = Rc::new(self.format);
        let follow = self.follow;
        let font_size = self.font_size;
        let suffix_size = self.suffix_size;
        let cell_h = font_size * CELL_HEIGHT_RATIO;
        let ink_override = self.text_color;
        let suffix_ink_override = self.suffix_color;

        let prev_state: PrevCounterState = Rc::new(RefCell::new(None));

        let accessible_value = Rc::clone(&value_fn);
        let accessible_fmt = Rc::clone(&format);
        let a11y_text = move || {
            let num = format_counter_number(accessible_value(), &accessible_fmt);
            let mut full = String::new();
            if !accessible_fmt.prefix.is_empty() {
                full.push_str(&accessible_fmt.prefix);
            }
            full.push_str(&num);
            if !accessible_fmt.suffix.is_empty() {
                full.push(' ');
                full.push_str(&accessible_fmt.suffix);
            }
            SharedString::from(full)
        };

        let drums = dynamic(move || {
            let current = value_fn();
            let formatted = format_counter_number(current, &format);
            let new_digits = extract_digits(&formatted);
            let (direction, old_digits) = match prev_state.borrow().as_ref() {
                Some((prev_val, prev_digits)) => {
                    let dir = if follow && current < *prev_val { -1 } else { 1 };
                    (dir, Some(prev_digits.clone()))
                }
                None => (1, None),
            };
            *prev_state.borrow_mut() = Some((current, new_digits.clone()));

            let ink = ink_override.unwrap_or_else(foreground);
            let suffix_ink = suffix_ink_override.unwrap_or_else(muted_foreground);

            let mut row = view()
                .flex_row()
                .items_baseline()
                .accessibility_elements_hidden(true);

            if !format.prefix.is_empty() {
                row = row.child(
                    text(format.prefix.clone())
                        .text_size(px(font_size))
                        .line_height(px(cell_h))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(ink),
                );
            }

            let total_digits = new_digits.len();
            let mut seen_digits = 0_usize;
            for ch in formatted.chars() {
                if let Some(d) = ch.to_digit(10) {
                    let from_end = total_digits.saturating_sub(1 + seen_digits);
                    seen_digits += 1;
                    let prev_digit = old_digits.as_ref().and_then(|old| {
                        let idx = old.len().checked_sub(1 + from_end)?;
                        old.get(idx).copied()
                    });
                    row = row.child(render_digit_column(
                        d as u8, prev_digit, direction, font_size, ink,
                    ));
                } else {
                    row = row.child(
                        view().h(px(cell_h)).justify_center().child(
                            text(ch.to_string())
                                .text_size(px(font_size))
                                .line_height(px(cell_h))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(ink),
                        ),
                    );
                }
            }

            if !format.suffix.is_empty() {
                row = row.child(
                    text(format.suffix.clone())
                        .ml(px(6.0))
                        .text_size(px(suffix_size))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(suffix_ink),
                );
            }

            row.into_element()
        });

        view()
            .flex_row()
            .items_center()
            .accessible(true)
            .label(a11y_text)
            .when_some(self.test_id, |v, id| v.test_id(id))
            .child(drums)
            .into_element()
    }
}

/// Convenience constructor for [`GlassCounter`].
pub fn glass_counter(value: impl Fn() -> f64 + 'static) -> GlassCounter {
    GlassCounter::new(value)
}
