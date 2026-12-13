//! Stage demo dispatcher for all 21 `ComponentGrid` tiles.

pub mod part1;
pub mod part2;
pub mod stage_grid;

use nsh_core::prelude::*;
use taitide_shared::tokens;

/// Renders the interactive Liquid Glass showcase stage for a catalog `slug`.
pub fn render_tile_demo(slug: &'static str) -> AnyElement {
    if let Some(el) = part1::render_demo(slug) {
        return el;
    }
    if let Some(el) = part2::render_demo(slug) {
        return el;
    }
    let label = slug.replace('-', " ");
    view()
        .items_center()
        .justify_center()
        .px_6()
        .py_3()
        .rounded_full()
        .border_1()
        .border_color(tokens::border)
        .bg(move || tokens::surface().opacity(0.65))
        .child(
            tokens::text_ui(text(label))
                .font_weight(FontWeight::MEDIUM)
                .text_color(tokens::muted_foreground),
        )
        .into_element()
}
