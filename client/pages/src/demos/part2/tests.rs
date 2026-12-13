use std::time::{Duration, UNIX_EPOCH};

use nsh_core::platform::Os;
use nsh_core::prelude::*;
use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Points, Root, Size};
use nsh_testing::{Headless, windowed_root};
use taitide_shared::sweep::sweep_root;
use taitide_shared::ui::toast::{ToastStore, glass_toaster};

use super::render_demo;

fn stage_box(slug: &'static str) -> impl IntoElement {
    view()
        .flex_1()
        .w_full()
        .p_6()
        .items_center()
        .justify_center()
        .child(render_demo(slug).unwrap())
}

macro_rules! stage_host {
    ($name:ident, $slug:expr) => {
        #[component]
        fn $name() -> impl IntoElement {
            stage_box($slug)
        }
    };
}

stage_host!(DropdownMenuStageHost, "dropdown-menu");
stage_host!(PopoverStageHost, "popover");
stage_host!(MenuStageHost, "menu");
stage_host!(SearchStageHost, "search");
stage_host!(InputStageHost, "input");
stage_host!(DialogStageHost, "dialog");
stage_host!(AccordionStageHost, "accordion");
stage_host!(ToastStageHost, "toast");
stage_host!(DateReelStageHost, "date-reel");

#[component]
fn ContextToastHost() -> impl IntoElement {
    let store = ToastStore::new();
    provide_context(store);
    sweep_root(move || {
        view()
            .flex_1()
            .w_full()
            .p_6()
            .items_center()
            .justify_center()
            .child(text(move || format!("ctx-count={}", store.count())))
            .child(render_demo("toast").unwrap())
            .child(glass_toaster(store).title("Notifications"))
    })
}

#[component]
fn SweepStageHost() -> impl IntoElement {
    sweep_root(move || stage_box("sweep"))
}

fn desktop_root(root: Root) -> Headless {
    let mut cfg = EngineConfig::new(root);
    cfg.viewport = Size::new(Points(1280.0), Points(800.0));
    cfg.environment.os = Os::MacOs;
    cfg.clock = Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000));
    Headless::start(cfg).unwrap()
}

#[test]
fn dispatcher_covers_all_part2_slugs_and_ignores_unknown() {
    let roots = [
        windowed_root::<DropdownMenuStageHost>(),
        windowed_root::<PopoverStageHost>(),
        windowed_root::<MenuStageHost>(),
        windowed_root::<SearchStageHost>(),
        windowed_root::<InputStageHost>(),
        windowed_root::<DialogStageHost>(),
        windowed_root::<AccordionStageHost>(),
        windowed_root::<ToastStageHost>(),
        windowed_root::<DateReelStageHost>(),
        windowed_root::<SweepStageHost>(),
    ];
    for root in roots {
        let mut app = desktop_root(root);
        let _settled = app.settle();
    }
    assert!(render_demo("button").is_none());
}

#[test]
fn demo_11_dropdown_menu_opens_and_closes_on_select_and_escape() {
    let mut app = desktop_root(windowed_root::<DropdownMenuStageHost>());
    app.wait_for("Options").unwrap();

    app.press("id:demo-dropdown-menu").unwrap();
    app.wait_for("Rename").unwrap();
    app.wait_for("Duplicate").unwrap();
    app.wait_for("Share").unwrap();
    app.wait_for("Delete").unwrap();

    app.press("Duplicate").unwrap();
    app.wait_for_gone("Rename", Duration::from_secs(1)).unwrap();

    app.press("id:demo-dropdown-menu").unwrap();
    app.wait_for("Delete").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("Delete", Duration::from_secs(1)).unwrap();
}

#[test]
fn demo_12_popover_unfolds_and_updates_trigger_label() {
    let mut app = desktop_root(windowed_root::<PopoverStageHost>());
    app.wait_for("Remind me").unwrap();

    app.press("id:demo-popover").unwrap();
    app.wait_for("We will send one notification, then leave you alone.")
        .unwrap();
    app.wait_for("In an hour").unwrap();
    app.wait_for("Tonight at 8").unwrap();
    app.wait_for("Tomorrow morning").unwrap();

    app.press("Tonight at 8").unwrap();
    app.wait_for_gone(
        "We will send one notification, then leave you alone.",
        Duration::from_secs(1),
    )
    .unwrap();
    assert!(app.screen().shows("Tonight at 8"));
}

#[test]
fn demo_13_menu_opens_nested_submenu_and_selects_item() {
    let mut app = desktop_root(windowed_root::<MenuStageHost>());
    app.wait_for("id:demo-menu").unwrap();

    app.press("id:demo-menu").unwrap();
    app.wait_for("Save to library").unwrap();
    app.wait_for("Share").unwrap();
    app.wait_for("Download").unwrap();
    app.wait_for("Move to").unwrap();
    app.wait_for("Delete").unwrap();

    app.press("Move to").unwrap();
    app.wait_for("Favourites").unwrap();
    app.wait_for("Archive").unwrap();
    app.wait_for("New folder…").unwrap();

    app.press("Archive").unwrap();
    app.wait_for_gone("Save to library", Duration::from_secs(1))
        .unwrap();
}

#[test]
fn demo_14_search_resolves_sync_and_async_layers_and_updates_placeholder() {
    let mut app = desktop_root(windowed_root::<SearchStageHost>());
    app.wait_for("Search").unwrap();

    app.press("Search").unwrap();
    app.fast_forward(Duration::from_millis(2100)).unwrap();
    app.wait_for("label:Apps").unwrap();

    app.type_text("Search", "n").unwrap();
    app.wait_for("Notes").unwrap();
    app.wait_for("New note").unwrap();

    app.fast_forward(Duration::from_millis(600)).unwrap();
    app.wait_for("Nawawi forty hadith.pdf").unwrap();

    app.press("Notes").unwrap();
    app.wait_for("Opened Notes. Search again").unwrap();
}

#[test]
fn demo_15_input_validates_empty_invalid_and_valid_emails() {
    let mut app = desktop_root(windowed_root::<InputStageHost>());
    app.wait_for("Email").unwrap();
    app.wait_for("Subscribe").unwrap();

    app.press("id:demo-input-subscribe").unwrap();
    app.wait_for("Enter your email address.").unwrap();

    app.fast_forward(Duration::from_millis(2400)).unwrap();
    app.wait_for_gone("Enter your email address.", Duration::from_secs(1))
        .unwrap();

    app.type_text("label:Email", "hollis").unwrap();
    app.press("id:demo-input-subscribe").unwrap();
    app.wait_for("Enter a valid email address.").unwrap();

    app.clear("label:Email").unwrap();
    app.type_text("label:Email", "alice@example.com").unwrap();
    app.press("id:demo-input-subscribe").unwrap();
    app.wait_for("Subscribed").unwrap();

    app.type_text("label:Email", "x").unwrap();
    app.wait_for("Subscribe").unwrap();
}

#[test]
fn demo_16_dialog_renames_board_and_cancels_cleanly() {
    let mut app = desktop_root(windowed_root::<DialogStageHost>());
    app.wait_for("Spring launch").unwrap();

    app.press("id:demo-dialog-trigger").unwrap();
    app.wait_for("Rename Board").unwrap();
    app.wait_for("Everyone on the team will see the new name.")
        .unwrap();

    app.clear("label:Board name").unwrap();
    app.type_text("label:Board name", "Autumn release").unwrap();
    app.press("Cancel").unwrap();
    app.wait_for_gone("Rename Board", Duration::from_secs(1))
        .unwrap();
    assert!(app.screen().shows("Spring launch"));

    app.press("id:demo-dialog-trigger").unwrap();
    app.wait_for("Rename Board").unwrap();
    app.clear("label:Board name").unwrap();
    app.type_text("label:Board name", "Winter sprint").unwrap();
    app.press("Save").unwrap();
    app.wait_for_gone("Rename Board", Duration::from_secs(1))
        .unwrap();
    app.wait_for("Winter sprint").unwrap();
}

#[test]
fn demo_17_accordion_expands_steps_and_closes_five_pillars() {
    let mut app = desktop_root(windowed_root::<AccordionStageHost>());
    for title in ["Shahada", "Salah", "Zakat", "Sawm", "Hajj"] {
        app.wait_for(title).unwrap();
    }

    app.press("label:Salah").unwrap();
    app.wait_for(
        "Five prayers a day, at dawn, noon, afternoon, sunset and night, facing the Kaaba.",
    )
    .unwrap();

    app.press("label:Next").unwrap();
    app.wait_for("One fortieth of the savings held for a year, given to those in need.")
        .unwrap();

    app.press("label:Previous").unwrap();
    app.wait_for(
        "Five prayers a day, at dawn, noon, afternoon, sunset and night, facing the Kaaba.",
    )
    .unwrap();

    app.press("label:Close").unwrap();
    app.wait_for("label:Salah").unwrap();
}

#[test]
fn demo_18_toast_cycles_notifications_in_isolated_and_context_hosts() {
    let mut isolated = desktop_root(windowed_root::<ToastStageHost>());
    isolated.wait_for("Notify").unwrap();

    isolated.press("id:demo-toast-notify").unwrap();
    isolated.wait_for("Message sent").unwrap();
    isolated.wait_for("To the whole design team").unwrap();
    isolated.wait_for("Undo").unwrap();

    isolated.press("Undo").unwrap();
    isolated
        .wait_for_gone("Message sent", Duration::from_secs(1))
        .unwrap();

    isolated.press("id:demo-toast-notify").unwrap();
    isolated.wait_for("Event created").unwrap();
    isolated.wait_for("Friday, June 12 at 10:00").unwrap();

    isolated.press("id:demo-toast-notify").unwrap();
    isolated.wait_for("Hollis joined the board").unwrap();

    isolated.press("Hollis joined the board").unwrap();
    isolated.wait_for("Notifications").unwrap();
    isolated.wait_for("Show less").unwrap();
    isolated.press("id:toast-show-less").unwrap();
    isolated
        .wait_for_gone("Show less", Duration::from_secs(1))
        .unwrap();

    let mut cfg = EngineConfig::new(windowed_root::<ContextToastHost>());
    cfg.viewport = Size::new(Points(1440.0), Points(900.0));
    cfg.environment.os = Os::MacOs;
    cfg.clock = Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000));
    let mut ctx_app = Headless::start(cfg).unwrap();
    ctx_app.wait_for("ctx-count=0").unwrap();
    ctx_app.press("id:demo-toast-notify").unwrap();
    ctx_app.wait_for("ctx-count=1").unwrap();
    ctx_app.wait_for("Message sent").unwrap();
}

#[test]
fn demo_19_date_reel_presets_drive_controller_and_readout() {
    let mut app = desktop_root(windowed_root::<DateReelStageHost>());
    app.wait_for("In an hour").unwrap();
    app.wait_for("Tomorrow, 9:00").unwrap();
    app.wait_for("Monday, 9:00").unwrap();
    app.wait_for("Saturday, December 12, 9:00 AM").unwrap();

    app.press("id:demo-date-reel-hour").unwrap();
    app.wait_for("Friday, December 11, 3:00 PM").unwrap();

    app.press("id:demo-date-reel-monday").unwrap();
    app.wait_for("Monday, December 14, 9:00 AM").unwrap();

    app.press("id:demo-date-reel-tomorrow").unwrap();
    app.wait_for("Saturday, December 12, 9:00 AM").unwrap();
}

#[test]
fn demo_20_sweep_pays_transitions_and_resets_order() {
    let mut cfg = EngineConfig::new(windowed_root::<SweepStageHost>());
    cfg.viewport = Size::new(Points(1280.0), Points(800.0));
    cfg.environment.os = Os::MacOs;
    cfg.clock = Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000));
    let mut app = Headless::start(cfg).unwrap();

    app.wait_for("$48.00").unwrap();
    app.wait_for("Pay now").unwrap();
    app.wait_for("Two tickets, Friday at 20:00").unwrap();

    app.press("id:demo-sweep-pay").unwrap();
    app.run_for(Duration::from_millis(800)).unwrap();
    app.wait_for("Paid").unwrap();
    app.wait_for("Back to the order").unwrap();

    app.press("id:demo-sweep-reset").unwrap();
    app.wait_for("$48.00").unwrap();
    app.wait_for("Pay now").unwrap();
    app.wait_for("Two tickets, Friday at 20:00").unwrap();
}
