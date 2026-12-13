use std::time::{Duration, SystemTime};

use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_testing::Headless;

use super::{GlassActionSweepConfig, glass_action_button};
use crate::icons::IconName;
use crate::sweep::{WavePalette, sweep_root};
use crate::tokens::hex_rgb;
use crate::ui::glass_layer::{GlassMaterial, GlassSize};

#[component]
fn ActionHarness() -> impl IntoElement {
    let reset = signal(0_u64);
    let completed = signal(0_u32);
    let swapped = signal(false);

    sweep_root(move || {
        view()
            .gap_3()
            .p_4()
            .child(text(move || format!("completed={}", completed.get())))
            .child(text(move || format!("swapped={}", swapped.get())))
            .child(
                glass_action_button("Deploy to production")
                    .size(GlassSize::Lg)
                    .material(GlassMaterial::Tinted)
                    .tint_rgb(hex_rgb(0x0a6cff))
                    .pending_label("Deploying")
                    .success_label("Deployed")
                    .icon(IconName::ArrowRight)
                    .duration_ms(1400)
                    .reset_key(reset)
                    .sweep(
                        GlassActionSweepConfig::center(WavePalette::Ocean)
                            .on_change(move || swapped.set(true)),
                    )
                    .on_complete(move || completed.update(|n| *n += 1))
                    .test_id("deploy-btn"),
            )
            .child(
                nsh_base::button()
                    .test_id("start-over")
                    .on_press(move || reset.update(|n| *n += 1))
                    .child(text("Start over")),
            )
    })
}

#[test]
fn action_button_transitions_through_pending_success_and_reset_key() {
    let mut app = Headless::start(EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(Root::of::<ActionHarness>())
    })
    .unwrap();

    app.wait_for("Deploy to production").unwrap();
    app.press("id:deploy-btn").unwrap();
    app.run_for(Duration::from_millis(1600)).unwrap();
    app.wait_for("Deployed").unwrap();
    assert!(app.screen().shows("completed=1"));
    assert!(app.screen().shows("swapped=true"));

    app.press("id:start-over").unwrap();
    app.wait_for("Deploy to production").unwrap();
}

#[component]
fn ErrorActionHarness() -> impl IntoElement {
    let errors = signal(0_u32);
    view()
        .gap_2()
        .p_4()
        .child(text(move || format!("errors={}", errors.get())))
        .child(
            glass_action_button("Publish")
                .pending_label("Publishing")
                .error_label("Retry publish")
                .duration_ms(0)
                .on_action(|| false)
                .on_error(move || errors.update(|e| *e += 1))
                .test_id("fail-btn"),
        )
}

#[test]
fn action_button_reverts_to_error_label_on_failure() {
    let mut app = Headless::start(EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(Root::of::<ErrorActionHarness>())
    })
    .unwrap();
    app.wait_for("Publish").unwrap();
    app.press("id:fail-btn").unwrap();
    app.wait_for("Retry publish").unwrap();
    assert!(app.screen().shows("errors=1"));
}
