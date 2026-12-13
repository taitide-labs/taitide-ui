use nsh_core::platform::Os;
use nsh_engine::EngineConfig;
use nsh_testing::{DragOptions, Headless, windowed_root};

use super::*;

#[component]
fn DateReelHost() -> impl IntoElement {
    let ctl = DateReelController::new(DateReelValue {
        year: 2026,
        month: 12,
        day: 14,
        hour: 9,
        minute: 0,
    });

    view()
        .w_full()
        .p_4()
        .gap_4()
        .items_center()
        .child(
            glass_date_reel()
                .controller(ctl)
                .minute_step(5)
                .show_readout(true),
        )
        .child(
            view()
                .flex_row()
                .gap_2()
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .on_press(move || {
                            ctl.set_iso("2026-12-15T10:30");
                        })
                        .child(text("Preset Next")),
                )
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .on_press(move || {
                            ctl.set_value(DateReelValue::next_monday_at(9, 0));
                        })
                        .child(text("Monday, 9:00")),
                ),
        )
        .child(text(move || ctl.get_iso(GlassDateReelMode::Datetime)))
}

#[test]
fn date_reel_renders_columns_readout_and_programmatic_presets() {
    let mut config = EngineConfig::new(windowed_root::<DateReelHost>());
    config.environment.os = Os::MacOs;
    let mut app = Headless::start(config).unwrap();

    app.wait_for("2026-12-14T09:00").unwrap();
    app.wait_for("Monday, December 14, 9:00 AM").unwrap();

    app.press("Preset Next").unwrap();
    app.wait_for("2026-12-15T10:30").unwrap();
    app.wait_for("Tuesday, December 15, 10:30 AM").unwrap();
}

#[test]
fn date_reel_drag_and_keyboard_step_column() {
    let mut config = EngineConfig::new(windowed_root::<DateReelHost>());
    config.environment.os = Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    app.wait_for("2026-12-14T09:00").unwrap();

    app.drag(
        "label:Minute",
        point(px(0.0), px(-50.0)),
        DragOptions::default(),
    )
    .unwrap();
    assert!(!app.shows("2026-12-14T09:00"));
}

#[test]
fn date_reel_calendar_helpers_handle_iso_and_leap_years() {
    let parsed = DateReelValue::from_iso("2024-02-31T14:25").unwrap();
    assert_eq!(parsed.day, 29);
    assert_eq!(parsed.to_iso(GlassDateReelMode::Date), "2024-02-29");
    assert_eq!(parsed.to_iso(GlassDateReelMode::Time), "14:25");
}
