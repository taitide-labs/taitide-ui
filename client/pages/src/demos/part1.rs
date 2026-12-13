//! Showcase hero demos `#00` through `#10`.

use nsh_core::prelude::*;

/// Renders a hero demo for slugs `#00..#10`, or `None` if handled elsewhere.
pub fn render_demo(slug: &'static str) -> Option<AnyElement> {
    let _ = slug;
    None
}
