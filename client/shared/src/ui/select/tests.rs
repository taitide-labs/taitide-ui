use std::time::{Duration, UNIX_EPOCH};

use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Points, Root, Size};
use nsh_testing::Headless;

use super::*;

#[component]
fn SelectHarness() -> impl IntoElement {
    let chosen = signal(None::<SharedString>);
    let last_event = signal(SharedString::from("none"));
    let options = vec![
        SelectOption::new("standard", "Standard"),
        SelectOption::new("express", "Express").description("Arrives tomorrow"),
        SelectOption::new("same-day", "Same day"),
        SelectOption::new("pickup", "Pickup (closed today)").disabled(true),
    ];

    view()
        .flex_1()
        .p_6()
        .gap_4()
        .child(text(move || format!("event={}", last_event.get())))
        .child(
            glass_select(options)
                .label("Delivery")
                .placeholder("Choose a speed")
                .value(chosen)
                .test_id("delivery-select")
                .on_change(move |val| {
                    last_event.set(val.unwrap_or_else(|| "none".into()));
                }),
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
fn select_opens_picks_option_and_updates_trigger() {
    let mut app = Headless::start(desktop_config(Root::of::<SelectHarness>())).unwrap();
    app.wait_for("Delivery").unwrap();
    app.wait_for("Choose a speed").unwrap();

    app.press("id:delivery-select").unwrap();
    app.wait_for("Express").unwrap();
    app.wait_for("Pickup (closed today)").unwrap();

    app.press("Express").unwrap();
    app.wait_for("event=express").unwrap();
    app.wait_for_gone("Same day", Duration::from_secs(1))
        .unwrap();
    assert!(app.screen().shows("Express"));
}

#[test]
fn select_ignores_disabled_option_and_dismisses_on_escape() {
    let mut app = Headless::start(desktop_config(Root::of::<SelectHarness>())).unwrap();
    app.wait_for("Choose a speed").unwrap();
    app.press("id:delivery-select").unwrap();
    app.wait_for("Pickup (closed today)").unwrap();
    assert!(
        !app.screen()
            .enabled("role:option[Pickup (closed today)]")
            .unwrap()
    );

    app.press_key("escape").unwrap();
    app.wait_for_gone("Standard", Duration::from_secs(1))
        .unwrap();
    app.wait_for("event=none").unwrap();
}
