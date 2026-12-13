use std::time::{Duration, UNIX_EPOCH};

use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Points, Root, Size};
use nsh_testing::Headless;

use super::*;
use crate::icons::IconName;

#[component]
fn PopoverHarness() -> impl IntoElement {
    let picked = signal(None::<SharedString>);

    view()
        .flex_1()
        .p_6()
        .gap_4()
        .child(text(move || {
            format!("picked={}", picked.get().unwrap_or_else(|| "none".into()))
        }))
        .child(
            GlassPopover::reactive(move || picked.get().unwrap_or_else(|| "Remind me".into()))
                .trigger_icon(IconName::AlarmClock)
                .title("Remind me")
                .description("We will send one notification, then leave you alone.")
                .test_id("remind-trigger")
                .actions(vec![
                    PopoverAction::new("In an hour")
                        .icon(IconName::AlarmClock)
                        .on_press(move || picked.set(Some("In an hour".into()))),
                    PopoverAction::new("Tonight at 8")
                        .icon(IconName::Moon)
                        .on_press(move || picked.set(Some("Tonight at 8".into()))),
                    PopoverAction::new("Tomorrow morning")
                        .icon(IconName::Sun)
                        .on_press(move || picked.set(Some("Tomorrow morning".into()))),
                ]),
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
fn popover_unfolds_picks_reminder_and_closes() {
    let mut app = Headless::start(desktop_config(Root::of::<PopoverHarness>())).unwrap();
    app.wait_for("Remind me").unwrap();

    app.press("id:remind-trigger").unwrap();
    app.wait_for("We will send one notification, then leave you alone.")
        .unwrap();
    app.wait_for("Tonight at 8").unwrap();

    app.press("Tonight at 8").unwrap();
    app.wait_for("picked=Tonight at 8").unwrap();
    app.wait_for_gone(
        "We will send one notification, then leave you alone.",
        Duration::from_secs(1),
    )
    .unwrap();
    assert!(app.screen().shows("Tonight at 8"));
}

#[test]
fn popover_dismisses_on_escape() {
    let mut app = Headless::start(desktop_config(Root::of::<PopoverHarness>())).unwrap();
    app.wait_for("Remind me").unwrap();

    app.press("id:remind-trigger").unwrap();
    app.wait_for("In an hour").unwrap();

    app.press_key("escape").unwrap();
    app.wait_for_gone("In an hour", Duration::from_secs(1))
        .unwrap();
    app.wait_for("picked=none").unwrap();
}
