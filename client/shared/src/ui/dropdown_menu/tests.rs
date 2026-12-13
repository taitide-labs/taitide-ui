use std::time::{Duration, UNIX_EPOCH};

use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Points, Root, Size};
use nsh_testing::Headless;

use super::*;
use crate::icons::IconName;

#[component]
fn DropdownHarness() -> impl IntoElement {
    let last_action = signal(SharedString::from("none"));
    let entries = vec![
        DropdownEntry::Item(
            DropdownItem::new("Rename")
                .icon(IconName::Edit)
                .on_select(move || last_action.set("rename".into())),
        ),
        DropdownEntry::Item(
            DropdownItem::new("Duplicate")
                .icon(IconName::Copy)
                .on_select(move || last_action.set("duplicate".into())),
        ),
        DropdownEntry::Item(
            DropdownItem::new("Share")
                .icon(IconName::Share)
                .on_select(move || last_action.set("share".into())),
        ),
        DropdownEntry::Separator,
        DropdownEntry::Item(
            DropdownItem::new("Delete")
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
        .child(
            glass_dropdown_menu("Options", entries)
                .over(PopupOver::Center)
                .test_id("options-menu"),
        )
}

fn desktop_config(root: Root) -> EngineConfig {
    EngineConfig {
        viewport: Size::new(Points(1280.0), Points(800.0)),
        clock: Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000)),
        ..EngineConfig::new(root)
    }
}

#[test]
fn dropdown_opens_executes_action_and_closes() {
    let mut app = Headless::start(desktop_config(Root::of::<DropdownHarness>())).unwrap();
    app.wait_for("Options").unwrap();

    app.press("id:options-menu").unwrap();
    app.wait_for("Rename").unwrap();
    app.wait_for("Duplicate").unwrap();
    app.wait_for("Share").unwrap();
    app.wait_for("Delete").unwrap();

    app.press("Duplicate").unwrap();
    app.wait_for("action=duplicate").unwrap();
    app.wait_for_gone("Rename", Duration::from_secs(1)).unwrap();
}

#[test]
fn dropdown_runs_destructive_item_and_closes_on_escape() {
    let mut app = Headless::start(desktop_config(Root::of::<DropdownHarness>())).unwrap();
    app.wait_for("Options").unwrap();

    app.press("id:options-menu").unwrap();
    app.wait_for("Delete").unwrap();

    app.press_key("escape").unwrap();
    app.wait_for_gone("Delete", Duration::from_secs(1)).unwrap();
    app.wait_for("action=none").unwrap();

    app.press("id:options-menu").unwrap();
    app.wait_for("Delete").unwrap();
    app.press("Delete").unwrap();
    app.wait_for("action=delete").unwrap();
}
