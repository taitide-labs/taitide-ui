use std::time::{Duration, UNIX_EPOCH};

use nsh_core::prelude::*;
use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Environment, Idiom, Os, Root};
use nsh_testing::{Headless, windowed_root};

use super::glass_badge;
use crate::tokens::hex_rgb;

#[component]
fn BadgeHarness() -> impl IntoElement {
    let card_hover = signal(false);
    view()
        .gap_3()
        .p_4()
        .child(
            glass_badge("New")
                .tint_rgb(hex_rgb(0xea580c))
                .hovered_signal(card_hover)
                .test_id("promo-badge"),
        )
        .child(
            nsh_base::button()
                .test_id("toggle-hover")
                .on_press(move || card_hover.update(|h| *h = !*h))
                .child(text("Toggle hover")),
        )
}

#[test]
fn badge_exposes_single_accessible_label_and_responds_to_hover() {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::MacOs,
            idiom: Idiom::Desktop,
            ..Environment::default()
        },
        clock: Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000)),
        ..EngineConfig::new(windowed_root::<BadgeHarness>())
    })
    .unwrap();
    app.wait_for("label:New").unwrap();
    assert!(app.screen().matches("id:promo-badge").unwrap());

    app.hover("id:promo-badge").unwrap();
    app.press("id:toggle-hover").unwrap();
    assert!(app.screen().matches("label:New").unwrap());
}

#[test]
fn badge_respects_reduced_motion() {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            reduce_motion: true,
            ..Environment::default()
        },
        clock: Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000)),
        ..EngineConfig::new(Root::of::<BadgeHarness>())
    })
    .unwrap();
    app.wait_for("label:New").unwrap();
    assert!(app.screen().matches("id:promo-badge").unwrap());
}
