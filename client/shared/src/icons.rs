//! Inline SVG icon and brand mark helpers built on `nsh_core::element::svg`.

mod brands;
mod strokes;

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

pub use brands::{BrandMark, brand_markup};
pub use strokes::{IconName, stroke_svg_markup};

/// Encodes raw SVG markup into an inline [`ImageSrc`] data URI.
pub fn svg_data_uri(markup: &str) -> ImageSrc {
    ImageSrc::svg_markup(markup)
}

/// Renders a square stroke [`IconName`] inheriting `currentColor` from `text_color`.
pub fn icon(name: IconName, size: f32) -> Svg {
    let markup = stroke_svg_markup(name);
    svg(svg_data_uri(&markup))
        .w(px(size))
        .h(px(size))
        .flex_shrink_0()
}

/// Renders a [`BrandMark`] at explicit width and height points, inheriting `currentColor`.
pub fn brand_mark(mark: BrandMark, width: f32, height: f32) -> Svg {
    svg(svg_data_uri(brand_markup(mark)))
        .w(px(width))
        .h(px(height))
        .flex_shrink_0()
}
