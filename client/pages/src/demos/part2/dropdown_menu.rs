//! Hero demo `#11` (`dropdown-menu`): centered `Options` trigger unfolding into actions.

use nsh_core::prelude::*;
use taitide_shared::icons::IconName;
use taitide_shared::ui::dropdown_menu::{DropdownEntry, DropdownItem, glass_dropdown_menu};
use taitide_shared::ui::popup::PopupOver;

use crate::demos::stage_grid::stage_grid;

#[component]
fn DropdownMenuDemo() -> impl IntoElement {
    let entries = vec![
        DropdownEntry::Item(DropdownItem::new("Rename").icon(IconName::Edit)),
        DropdownEntry::Item(DropdownItem::new("Duplicate").icon(IconName::Copy)),
        DropdownEntry::Item(DropdownItem::new("Share").icon(IconName::Share)),
        DropdownEntry::Separator,
        DropdownEntry::Item(
            DropdownItem::new("Delete")
                .icon(IconName::Trash)
                .destructive(true),
        ),
    ];

    view()
        .relative()
        .w_full()
        .min_h(px(300.0))
        .items_center()
        .justify_center()
        .child(stage_grid(13, 7, 40.0, 0.0))
        .child(
            glass_dropdown_menu("Options", entries)
                .over(PopupOver::Center)
                .test_id("demo-dropdown-menu"),
        )
}

/// Renders the live `Dropdown Menu` hero stage.
pub fn render() -> AnyElement {
    dropdown_menu_demo().into_element()
}
