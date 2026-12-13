//! Showcase hero demos `#00` through `#10`.

mod actions;
mod controls;
mod overlays;
mod showcase;
#[cfg(test)]
mod tests;

use nsh_core::prelude::*;

/// Renders a hero demo for slugs `#00..#10`, or `None` if handled elsewhere.
pub fn render_demo(slug: &'static str) -> Option<AnyElement> {
    match slug {
        "button" => Some(actions::render_button_demo()),
        "action-button" => Some(actions::render_action_button_demo()),
        "tabs" => Some(actions::render_tabs_demo()),
        "badge" => Some(showcase::render_badge_demo()),
        "slide-to-confirm" => Some(showcase::render_slide_to_confirm_demo()),
        "card" => Some(showcase::render_card_demo()),
        "slider" => Some(controls::render_slider_demo()),
        "switch" => Some(controls::render_switch_demo()),
        "checkbox" => Some(controls::render_checkbox_demo()),
        "select" => Some(overlays::render_select_demo()),
        "button-group" => Some(overlays::render_button_group_demo()),
        _ => None,
    }
}
