use std::time::{Duration, UNIX_EPOCH};

use nsh_core::prelude::*;
use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

use super::glass_card;
use crate::ui::glass_layer::GlassMaterial;

#[component]
fn CardHarness() -> impl IntoElement {
    view()
        .flex_row()
        .gap_4()
        .p_4()
        .child(
            glass_card()
                .square(176.0)
                .padding(16.0)
                .justify_between(true)
                .test_id("weather-card")
                .child(text("Istanbul"))
                .child(text("16°")),
        )
        .child(
            glass_card()
                .material(GlassMaterial::Clear)
                .blur(0.0)
                .tint(0.3)
                .render_scale(1.0)
                .width(256.0)
                .height(176.0)
                .test_id("schedule-card")
                .child(text("Design review"))
                .child(text("Team standup")),
        )
}

#[test]
fn card_renders_frosted_and_clear_children_crisply() {
    let mut app = Headless::start(EngineConfig {
        clock: Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000)),
        ..EngineConfig::new(Root::of::<CardHarness>())
    })
    .unwrap();
    app.wait_for("Istanbul").unwrap();
    assert!(app.screen().matches("id:weather-card").unwrap());
    assert!(app.screen().matches("id:schedule-card").unwrap());
    assert!(app.screen().shows("16°"));
    assert!(app.screen().shows("Design review"));
    assert!(app.screen().shows("Team standup"));
}
