//! Hero demo `#13` (`menu`): round ellipsis trigger growing into nested action menu.

use nsh_core::prelude::*;
use taitide_shared::icons::IconName;
use taitide_shared::ui::menu::{GlassMenu, GlassMenuEntry, GlassMenuItem, GlassMenuSubmenu};

use crate::demos::stage_grid::stage_grid;

#[component]
fn MenuDemo() -> impl IntoElement {
    let entries = vec![
        GlassMenuEntry::Item(GlassMenuItem::new("Save to library").icon(IconName::Bookmark)),
        GlassMenuEntry::Item(GlassMenuItem::new("Share").icon(IconName::Share)),
        GlassMenuEntry::Item(GlassMenuItem::new("Download").icon(IconName::Download)),
        GlassMenuEntry::Submenu(
            GlassMenuSubmenu::new(
                "Move to",
                vec![
                    GlassMenuEntry::Item(GlassMenuItem::new("Favourites")),
                    GlassMenuEntry::Item(GlassMenuItem::new("Archive")),
                    GlassMenuEntry::Item(GlassMenuItem::new("New folder…")),
                ],
            )
            .icon(IconName::Folder),
        ),
        GlassMenuEntry::Separator,
        GlassMenuEntry::Item(
            GlassMenuItem::new("Delete")
                .icon(IconName::Trash)
                .destructive(true),
        ),
    ];

    view()
        .relative()
        .w_full()
        .min_h(px(360.0))
        .items_center()
        .justify_center()
        .child(stage_grid(13, 9, 40.0, 0.0))
        .child(GlassMenu::icon(IconName::MoreHorizontal, "Actions", entries).test_id("demo-menu"))
}

/// Renders the live `Menu` hero stage.
pub fn render() -> AnyElement {
    menu_demo().into_element()
}
