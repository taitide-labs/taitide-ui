use std::time::{Duration, SystemTime};

use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_testing::{DragOptions, Headless};

use super::{glass_slide_to_confirm, should_confirm_drag};
use crate::tokens::hex_rgb;
use crate::ui::glass_layer::GlassSize;

#[test]
fn slide_threshold_and_flick_detection_work_accurately() {
    assert!(!should_confirm_drag(120.0, 0.0, 200.0, 0.9));
    assert!(should_confirm_drag(185.0, 0.0, 200.0, 0.9));
    assert!(should_confirm_drag(110.0, 750.0, 200.0, 0.9));
    assert!(!should_confirm_drag(60.0, 750.0, 200.0, 0.9));
}

#[component]
fn AutoResetSlideHarness() -> impl IntoElement {
    let confirmed = signal(0_u32);
    let resets = signal(0_u32);
    view()
        .gap_3()
        .p_4()
        .child(text(move || format!("confirmed={}", confirmed.get())))
        .child(text(move || format!("resets={}", resets.get())))
        .child(
            glass_slide_to_confirm("Slide to stop")
                .size(GlassSize::Xl)
                .width(288.0)
                .fill(false)
                .mirror(true)
                .square_stop_icon(true)
                .fill_rgb(hex_rgb(0x171717))
                .success_label("Stopped")
                .reset_after_ms(400)
                .test_id("alarm-slide")
                .on_confirm(move || confirmed.update(|n| *n += 1))
                .on_reset(move || resets.update(|n| *n += 1)),
        )
}

#[component]
fn LockedSlideHarness() -> impl IntoElement {
    let confirmed = signal(0_u32);
    view()
        .gap_3()
        .p_4()
        .child(text(move || format!("confirmed={}", confirmed.get())))
        .child(
            glass_slide_to_confirm("Slide to send")
                .size(GlassSize::Md)
                .width(260.0)
                .success_label("Sent")
                .test_id("send-slide")
                .on_confirm(move || confirmed.update(|n| *n += 1)),
        )
}

#[test]
fn slide_snaps_back_before_threshold_and_confirms_then_auto_resets() {
    let mut app = Headless::start(EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(Root::of::<AutoResetSlideHarness>())
    })
    .unwrap();

    app.wait_for("Slide to stop").unwrap();
    assert!(app.screen().matches("role:adjustable").unwrap());

    app.drag(
        "id:alarm-slide",
        point(px(60.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    assert!(app.screen().shows("confirmed=0"));
    assert!(app.screen().shows("Slide to stop"));

    app.drag(
        "id:alarm-slide",
        point(px(220.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    app.wait_for("Slide to stop").unwrap();
    assert!(app.screen().shows("confirmed=1"));
    assert!(app.screen().shows("resets=1"));
}

#[test]
fn slide_stays_locked_when_reset_after_is_zero() {
    let mut app = Headless::start(EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(Root::of::<LockedSlideHarness>())
    })
    .unwrap();
    app.wait_for("Slide to send").unwrap();

    app.drag(
        "id:send-slide",
        point(px(220.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("Sent").unwrap();
    assert!(app.screen().shows("confirmed=1"));
}
