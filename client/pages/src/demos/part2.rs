//! Showcase hero demos `#11` through `#20`.

mod accordion;
mod date_reel;
mod dialog;
mod dropdown_menu;
mod input;
mod menu;
mod popover;
mod search;
mod sweep;
mod toast;

#[cfg(test)]
mod tests;

use nsh_core::prelude::*;

/// Renders a hero demo for slugs `#11..#20`, or `None` if handled elsewhere.
pub fn render_demo(slug: &'static str) -> Option<AnyElement> {
    match slug {
        "dropdown-menu" => Some(dropdown_menu::render()),
        "popover" => Some(popover::render()),
        "menu" => Some(menu::render()),
        "search" => Some(search::render()),
        "input" => Some(input::render()),
        "dialog" => Some(dialog::render()),
        "accordion" => Some(accordion::render()),
        "toast" => Some(toast::render()),
        "date-reel" => Some(date_reel::render()),
        "sweep" => Some(sweep::render()),
        _ => None,
    }
}
