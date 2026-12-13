//! Stage demo hook for the 21 `ComponentGrid` tiles (Wave 3 integration point).

use nsh_core::prelude::*;
use taitide_shared::tokens;

/// Renders the interactive Liquid Glass showcase stage for a catalog `slug`.
pub fn render_tile_demo(slug: &'static str) -> AnyElement {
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
