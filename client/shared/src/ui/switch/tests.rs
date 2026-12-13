use std::time::{Duration, UNIX_EPOCH};

use nsh_core::platform::Os;
use nsh_core::time::Clock;
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

use super::*;

#[component]
fn SwitchHost() -> impl IntoElement {
    let on = signal(true);
    view()
        .p_6()
        .gap_4()
        .child(
            glass_switch()
                .label("Notifications")
                .description("Banners and sounds")
                .checked(on)
                .on_change(move |next| on.set(next)),
        )
        .child(text(
            move || {
                if on.get() { "State: ON" } else { "State: OFF" }
            },
        ))
}

#[component]
fn UncontrolledSwitchHost() -> impl IntoElement {
    let changes = signal(0_u32);
    view()
        .p_6()
        .gap_4()
        .child(
            glass_switch()
                .label("Airplane Mode")
                .default_checked(false)
                .label_side(GlassSwitchLabelSide::Left)
                .on_change(move |_| changes.update(|c| *c += 1)),
        )
        .child(text(move || format!("Changes: {}", changes.get())))
}

#[test]
fn switch_toggles_on_press_and_keyboard() {
    let mut config = EngineConfig::new(windowed_root::<SwitchHost>());
    config.environment.os = Os::MacOs;
    config.clock = Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000));
    let mut app = Headless::start(config).unwrap();
    app.wait_for("Notifications").unwrap();
    app.wait_for("Banners and sounds").unwrap();
    app.wait_for("State: ON").unwrap();

    app.press("role:switch").unwrap();
    app.wait_for("State: OFF").unwrap();

    app.press_key("tab").unwrap();
    app.press_key("space").unwrap();
    app.wait_for("State: ON").unwrap();
}

#[test]
fn uncontrolled_switch_toggles_and_reports_changes() {
    let mut config = EngineConfig::new(windowed_root::<UncontrolledSwitchHost>());
    config.clock = Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000));
    let mut app = Headless::start(config).unwrap();
    app.wait_for("Airplane Mode").unwrap();
    app.wait_for("Changes: 0").unwrap();
    app.press("role:switch").unwrap();
    app.wait_for("Changes: 1").unwrap();
}
