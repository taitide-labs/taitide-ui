use std::time::{Duration, UNIX_EPOCH};

use nsh_core::prelude::*;
use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Environment, Idiom, Os};
use nsh_testing::{DragOptions, Headless, windowed_root};

use super::{GlassButton, IconPosition, glass_button};
use crate::icons::IconName;
use crate::tokens::hex_rgb;
use crate::ui::glass_layer::{GlassMaterial, GlassSize};

fn desktop_config() -> EngineConfig {
    EngineConfig {
        environment: Environment {
            os: Os::MacOs,
            idiom: Idiom::Desktop,
            ..Environment::default()
        },
        clock: Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000)),
        ..EngineConfig::new(windowed_root::<ButtonHarness>())
    }
}

#[component]
fn ButtonHarness() -> impl IntoElement {
    let clicks = signal(0_u32);
    let disabled_clicks = signal(0_u32);
    view()
        .gap_3()
        .p_4()
        .child(text(move || format!("clicks={}", clicks.get())))
        .child(text(move || format!("disabled={}", disabled_clicks.get())))
        .child(
            glass_button("Play")
                .size(GlassSize::Xl)
                .tint(0.0)
                .icon(IconName::Play)
                .icon_position(IconPosition::Start)
                .test_id("play-btn")
                .on_press(move || clicks.update(|c| *c += 1)),
        )
        .child(
            GlassButton::new("Save")
                .material(GlassMaterial::Tinted)
                .tint_rgb(hex_rgb(0x0a6cff))
                .size(GlassSize::Md)
                .pull(false)
                .disabled(true)
                .test_id("disabled-btn")
                .on_press(move || disabled_clicks.update(|c| *c += 1)),
        )
}

#[test]
fn button_renders_and_handles_press_and_disabled() {
    let mut app = Headless::start(desktop_config()).unwrap();
    app.wait_for("clicks=0").unwrap();
    app.wait_for("Play").unwrap();
    assert!(app.screen().matches("role:button[Play]").unwrap());
    assert!(app.screen().enabled("id:play-btn").unwrap());
    assert!(!app.screen().enabled("id:disabled-btn").unwrap());

    app.hover("id:play-btn").unwrap();
    app.press("id:play-btn").unwrap();
    app.wait_for("clicks=1").unwrap();

    assert!(app.press("id:disabled-btn").is_err());
    assert!(app.screen().shows("disabled=0"));
}

#[test]
fn button_handles_gel_drag_without_panic() {
    let mut app = Headless::start(desktop_config()).unwrap();
    app.wait_for("Play").unwrap();
    app.drag(
        "id:play-btn",
        point(px(36.0), px(12.0)),
        DragOptions::default(),
    )
    .unwrap();
    assert!(app.screen().shows("Play"));
}
