use std::time::{Duration, UNIX_EPOCH};

use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Points, Root, Size};
use nsh_testing::Headless;

use super::*;
use crate::icons::IconName;

#[component]
fn MenuHarness() -> impl IntoElement {
    let last_action = signal(SharedString::from("none"));
    let pinned = signal(false);

    let entries = vec![
        GlassMenuEntry::Item(
            GlassMenuItem::new("Save to library")
                .icon(IconName::Bookmark)
                .shortcut("⌘S")
                .on_select(move || last_action.set("save".into())),
        ),
        GlassMenuEntry::Item(
            GlassMenuItem::new("Share")
                .icon(IconName::Share)
                .on_select(move || last_action.set("share".into())),
        ),
        GlassMenuEntry::Item(
            GlassMenuItem::new("Download")
                .icon(IconName::Download)
                .on_select(move || last_action.set("download".into())),
        ),
        GlassMenuEntry::Checkbox(
            GlassMenuCheckboxItem::new("Pinned", pinned)
                .on_change(move |v| last_action.set(format!("pinned={v}").into())),
        ),
        GlassMenuEntry::Submenu(
            GlassMenuSubmenu::new(
                "Move to",
                vec![
                    GlassMenuEntry::Item(
                        GlassMenuItem::new("Favourites")
                            .on_select(move || last_action.set("move-favourites".into())),
                    ),
                    GlassMenuEntry::Item(
                        GlassMenuItem::new("Archive")
                            .on_select(move || last_action.set("move-archive".into())),
                    ),
                    GlassMenuEntry::Item(
                        GlassMenuItem::new("New folder…")
                            .on_select(move || last_action.set("move-new".into())),
                    ),
                ],
            )
            .icon(IconName::Folder),
        ),
        GlassMenuEntry::Separator,
        GlassMenuEntry::Item(
            GlassMenuItem::new("Delete")
                .icon(IconName::Trash)
                .destructive(true)
                .on_select(move || last_action.set("delete".into())),
        ),
    ];

    view()
        .flex_1()
        .p_6()
        .gap_4()
        .child(text(move || format!("action={}", last_action.get())))
        .child(glass_menu_icon(IconName::MoreHorizontal, "More", entries).test_id("menu-trigger"))
}

fn desktop_config(root: Root) -> EngineConfig {
    EngineConfig {
        viewport: Size::new(Points(1280.0), Points(800.0)),
        clock: Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000)),
        ..EngineConfig::new(root)
    }
}

#[test]
fn menu_opens_and_triggers_nested_submenu_action() {
    let mut app = Headless::start(desktop_config(Root::of::<MenuHarness>())).unwrap();
    app.wait_for("action=none").unwrap();

    app.press("id:menu-trigger").unwrap();
    app.wait_for("Save to library").unwrap();
    app.wait_for("Move to").unwrap();

    app.press("Move to").unwrap();
    app.wait_for("Favourites").unwrap();
    app.wait_for("Archive").unwrap();
    app.wait_for("New folder…").unwrap();

    app.press("Archive").unwrap();
    app.wait_for("action=move-archive").unwrap();
    app.wait_for_gone("Save to library", Duration::from_secs(1))
        .unwrap();
}

#[test]
fn menu_checkbox_toggles_and_escape_dismisses() {
    let mut app = Headless::start(desktop_config(Root::of::<MenuHarness>())).unwrap();
    app.wait_for("action=none").unwrap();

    app.press("id:menu-trigger").unwrap();
    app.wait_for("Pinned").unwrap();

    app.press("Pinned").unwrap();
    app.wait_for("action=pinned=true").unwrap();
    assert!(app.screen().shows("Delete"));

    app.press_key("escape").unwrap();
    app.wait_for_gone("Delete", Duration::from_secs(1)).unwrap();
}
