use std::time::{Duration, UNIX_EPOCH};

use nsh_core::prelude::*;
use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

use super::{GlassCounterFormat, format_counter_number, glass_counter};

#[test]
fn counter_formats_decimals_commas_and_negatives() {
    let default = GlassCounterFormat::default();
    assert_eq!(format_counter_number(8.4, &default), "8.4");
    assert_eq!(format_counter_number(52.1, &default), "52.1");
    assert_eq!(format_counter_number(214.0, &default), "214");
    assert_eq!(format_counter_number(2480.0, &default), "2,480");
    assert_eq!(
        format_counter_number(-1_234_567.5, &default),
        "-1,234,567.5"
    );

    let fixed = GlassCounterFormat {
        decimals: Some(2),
        thousands_sep: true,
        ..GlassCounterFormat::default()
    };
    assert_eq!(format_counter_number(48.0, &fixed), "48.00");
}

#[component]
fn CounterHarness() -> impl IntoElement {
    let distance = signal(52.1_f64);
    view()
        .gap_3()
        .p_4()
        .child(
            glass_counter(move || distance.get())
                .suffix("km")
                .test_id("distance-counter"),
        )
        .child(
            nsh_base::button()
                .test_id("to-year")
                .on_press(move || distance.set(2480.0))
                .child(text("Year")),
        )
        .child(
            nsh_base::button()
                .test_id("to-day")
                .on_press(move || distance.set(8.4))
                .child(text("Day")),
        )
}

#[test]
fn counter_updates_accessible_value_when_signal_changes() {
    let mut app = Headless::start(EngineConfig {
        clock: Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000)),
        ..EngineConfig::new(Root::of::<CounterHarness>())
    })
    .unwrap();
    app.wait_for("label:52.1 km").unwrap();

    app.press("id:to-year").unwrap();
    app.wait_for("label:2,480 km").unwrap();

    app.press("id:to-day").unwrap();
    app.wait_for("label:8.4 km").unwrap();
}
