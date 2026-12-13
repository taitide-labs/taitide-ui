use std::time::{Duration, UNIX_EPOCH};

use nsh_core::platform::Os;
use nsh_core::time::Clock;
use nsh_engine::EngineConfig;
use nsh_testing::{DragOptions, Headless, windowed_root};

use super::*;
use crate::icons::IconName;

#[component]
fn SliderHost() -> impl IntoElement {
    let brightness = signal(40.0_f64);
    view().w_full().p_6().child(
        glass_slider()
            .label("Brightness")
            .value(brightness)
            .start_icon(IconName::Moon)
            .end_icon(IconName::Sun)
            .on_change(move |v| brightness.set(v)),
    )
}

#[component]
fn UncontrolledSliderHost() -> impl IntoElement {
    view().w_full().p_6().child(
        glass_slider()
            .label("Volume")
            .default_value(25.0)
            .min(0.0)
            .max(100.0)
            .step(5.0),
    )
}

fn start_macos(root: nsh_engine::Root) -> Headless {
    let mut config = EngineConfig::new(root);
    config.environment.os = Os::MacOs;
    config.clock = Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000));
    Headless::start(config).unwrap()
}

#[test]
fn slider_renders_label_value_and_steps_with_keyboard() {
    let mut app = start_macos(windowed_root::<SliderHost>());
    app.wait_for("Brightness").unwrap();
    app.wait_for("40").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("41").unwrap();
    app.press_key("left").unwrap();
    app.wait_for("40").unwrap();
}

#[test]
fn slider_drag_updates_value() {
    let mut app = start_macos(windowed_root::<SliderHost>());
    app.wait_for("40").unwrap();
    app.drag(
        "role:adjustable",
        point(px(60.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    assert!(!app.shows("40"));
}

#[test]
fn uncontrolled_slider_keyboard_and_step() {
    let mut app = start_macos(windowed_root::<UncontrolledSliderHost>());
    app.wait_for("Volume").unwrap();
    app.wait_for("25").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("30").unwrap();
    app.press_key("home").unwrap();
    app.wait_for("0").unwrap();
    app.press_key("end").unwrap();
    app.wait_for("100").unwrap();
}
