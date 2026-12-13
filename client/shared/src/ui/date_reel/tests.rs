use std::time::{Duration, UNIX_EPOCH};

use nsh_core::platform::Os;
use nsh_core::time::Clock;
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
    config.clock = Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000));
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
    config.clock = Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000));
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

    let time_only = DateReelValue::from_iso("14:35").unwrap();
    assert_eq!(time_only.hour, 14);
    assert_eq!(time_only.minute, 35);
    assert_eq!(time_only.year, DateReelValue::default().year);

    let date_only = DateReelValue::from_iso("2025-07-04").unwrap();
    assert_eq!(
        date_only,
        DateReelValue {
            year: 2025,
            month: 7,
            day: 4,
            hour: 9,
            minute: 0,
        }
    );

    let expected_days = [
        (1, 31),
        (2, 28),
        (3, 31),
        (4, 30),
        (5, 31),
        (6, 30),
        (7, 31),
        (8, 31),
        (9, 30),
        (10, 31),
        (11, 30),
        (12, 31),
    ];
    for (m, expected) in expected_days {
        assert_eq!(days_in_month(2026, m), expected);
    }
    assert_eq!(days_in_month(2000, 2), 29);
    assert_eq!(days_in_month(1900, 2), 28);
    assert_eq!(days_in_month(2024, 2), 29);
}

#[test]
fn date_reel_add_days_covers_year_leap_and_bce_boundaries() {
    let dec31 = DateReelValue {
        year: 2026,
        month: 12,
        day: 31,
        hour: 15,
        minute: 45,
    };
    assert_eq!(
        dec31.add_days(1),
        DateReelValue {
            year: 2027,
            month: 1,
            day: 1,
            hour: 15,
            minute: 45,
        }
    );
    assert_eq!(
        dec31.add_days(-1),
        DateReelValue {
            year: 2026,
            month: 12,
            day: 30,
            hour: 15,
            minute: 45,
        }
    );
    let y2k_leap = DateReelValue {
        year: 2000,
        month: 2,
        day: 28,
        hour: 0,
        minute: 0,
    };
    assert_eq!(y2k_leap.add_days(1).day, 29);
    assert_eq!(y2k_leap.add_days(2).month, 3);
    assert_eq!(y2k_leap.add_days(2).day, 1);

    let bce = DateReelValue {
        year: -1,
        month: 12,
        day: 31,
        hour: 6,
        minute: 15,
    };
    let year_zero = bce.add_days(1);
    assert_eq!((year_zero.year, year_zero.month, year_zero.day), (0, 1, 1));
    assert_eq!(year_zero.add_days(-1), bce);
    let deep_bce = DateReelValue {
        year: -500,
        month: 6,
        day: 15,
        hour: 0,
        minute: 0,
    };
    assert_eq!(deep_bce.add_days(20).add_days(-20), deep_bce);
}

#[test]
fn date_reel_polite_formatting_covers_months_weekdays_and_noon_midnight() {
    let noon = DateReelValue {
        year: 2026,
        month: 1,
        day: 4,
        hour: 12,
        minute: 0,
    };
    assert_eq!(
        noon.format_polite(GlassDateReelMode::Time, false),
        "12:00 PM"
    );
    assert_eq!(noon.format_polite(GlassDateReelMode::Time, true), "12:00");
    let midnight = DateReelValue {
        hour: 0,
        minute: 5,
        ..noon
    };
    assert_eq!(
        midnight.format_polite(GlassDateReelMode::Time, false),
        "12:05 AM"
    );
    assert_eq!(
        midnight.format_polite(GlassDateReelMode::Time, true),
        "00:05"
    );

    let short_months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let full_months = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    for (idx, (short_m, full_m)) in short_months.iter().zip(full_months.iter()).enumerate() {
        let month = (idx + 1) as u8;
        assert_eq!(short_month_name(month), *short_m);
        let d = DateReelValue {
            year: 2026,
            month,
            day: 10,
            hour: 9,
            minute: 0,
        };
        assert!(
            d.format_polite(GlassDateReelMode::Date, false)
                .contains(full_m)
        );
    }

    let weekdays = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    for (offset, wd_name) in weekdays.iter().enumerate() {
        let d = DateReelValue {
            year: 2026,
            month: 1,
            day: 4 + offset as u8,
            hour: 9,
            minute: 0,
        };
        assert!(
            d.format_polite(GlassDateReelMode::Date, false)
                .starts_with(wd_name)
        );
    }
}

#[test]
fn date_reel_column_spin_formatting_and_shortest_delta_are_exact() {
    let base = DateReelValue {
        year: 2026,
        month: 1,
        day: 31,
        hour: 13,
        minute: 15,
    };

    let next_month = spin_date_reel_column(
        base,
        DateReelColumn::Month,
        1,
        2020,
        2030,
        5,
        HourCycle::Twelve,
    );
    assert_eq!((next_month.month, next_month.day), (2, 28));

    let next_day = spin_date_reel_column(
        base,
        DateReelColumn::Day,
        1,
        2020,
        2030,
        5,
        HourCycle::Twelve,
    );
    assert_eq!(next_day.day, 1);

    let next_year = spin_date_reel_column(
        base,
        DateReelColumn::Year,
        2,
        2030,
        2020,
        5,
        HourCycle::Twelve,
    );
    assert_eq!(next_year.year, 2028);

    let clamped_year = spin_date_reel_column(
        base,
        DateReelColumn::Year,
        50,
        2020,
        2030,
        5,
        HourCycle::Twelve,
    );
    assert_eq!(clamped_year.year, 2030);

    let extreme_year = spin_date_reel_column(
        base,
        DateReelColumn::Year,
        1,
        i32::MIN,
        i32::MAX,
        5,
        HourCycle::Twelve,
    );
    assert_eq!(extreme_year.year, 2027);
}

#[test]
fn date_reel_spin_time_columns_handle_12h_24h_and_day_period() {
    let base = DateReelValue {
        year: 2026,
        month: 1,
        day: 31,
        hour: 13,
        minute: 15,
    };
    let hour_12_pm = spin_date_reel_column(
        base,
        DateReelColumn::Hour,
        2,
        2020,
        2030,
        5,
        HourCycle::Twelve,
    );
    assert_eq!(hour_12_pm.hour, 15);

    let midnight_12 = spin_date_reel_column(
        DateReelValue { hour: 0, ..base },
        DateReelColumn::Hour,
        1,
        2020,
        2030,
        5,
        HourCycle::Twelve,
    );
    assert_eq!(midnight_12.hour, 1);

    let hour_24 = spin_date_reel_column(
        DateReelValue { hour: 23, ..base },
        DateReelColumn::Hour,
        2,
        2020,
        2030,
        5,
        HourCycle::TwentyFour,
    );
    assert_eq!(hour_24.hour, 1);

    let minute_step = spin_date_reel_column(
        base,
        DateReelColumn::Minute,
        3,
        2020,
        2030,
        5,
        HourCycle::Twelve,
    );
    assert_eq!(minute_step.minute, 30);

    let to_am = spin_date_reel_column(
        base,
        DateReelColumn::DayPeriod,
        -1,
        2020,
        2030,
        5,
        HourCycle::Twelve,
    );
    assert_eq!(to_am.hour, 1);

    let to_pm = spin_date_reel_column(
        to_am,
        DateReelColumn::DayPeriod,
        1,
        2020,
        2030,
        5,
        HourCycle::Twelve,
    );
    assert_eq!(to_pm.hour, 13);
}

#[test]
fn date_reel_format_entry_and_shortest_delta_are_exact() {
    let month_spec = ColumnSpec {
        kind: ColumnKind::Month,
        min: 1,
        count: 12,
        step: 1,
        cyclic: true,
        width_pt: 52.0,
        label: "Month",
    };
    assert_eq!(
        month_spec.format_entry(0, HourCycle::Twelve).as_deref(),
        Some("Jan")
    );
    assert_eq!(
        month_spec.format_entry(-1, HourCycle::Twelve).as_deref(),
        Some("Dec")
    );
    assert_eq!(
        month_spec.format_entry(12, HourCycle::Twelve).as_deref(),
        Some("Jan")
    );

    let year_spec = ColumnSpec {
        kind: ColumnKind::Year,
        min: 2020,
        count: 5,
        step: 1,
        cyclic: false,
        width_pt: 62.0,
        label: "Year",
    };
    assert_eq!(year_spec.format_entry(-1, HourCycle::Twelve), None);
    assert_eq!(
        year_spec.format_entry(0, HourCycle::Twelve).as_deref(),
        Some("2020")
    );
    assert_eq!(
        year_spec.format_entry(4, HourCycle::Twelve).as_deref(),
        Some("2024")
    );
    assert_eq!(year_spec.format_entry(5, HourCycle::Twelve), None);

    let min_spec = ColumnSpec {
        kind: ColumnKind::Minute,
        min: 0,
        count: 12,
        step: 5,
        cyclic: true,
        width_pt: 42.0,
        label: "Minute",
    };
    assert_eq!(
        min_spec.format_entry(1, HourCycle::Twelve).as_deref(),
        Some("05")
    );
    assert_eq!(
        min_spec.format_entry(3, HourCycle::Twelve).as_deref(),
        Some("15")
    );

    let hour24_spec = ColumnSpec {
        kind: ColumnKind::Hour,
        min: 0,
        count: 24,
        step: 1,
        cyclic: true,
        width_pt: 40.0,
        label: "Hour",
    };
    assert_eq!(
        hour24_spec
            .format_entry(5, HourCycle::TwentyFour)
            .as_deref(),
        Some("05")
    );
    assert_eq!(
        hour24_spec.format_entry(5, HourCycle::Twelve).as_deref(),
        Some("5")
    );

    let period_spec = ColumnSpec {
        kind: ColumnKind::DayPeriod,
        min: 0,
        count: 2,
        step: 1,
        cyclic: false,
        width_pt: 46.0,
        label: "AM/PM",
    };
    assert_eq!(
        period_spec.format_entry(0, HourCycle::Twelve).as_deref(),
        Some("AM")
    );
    assert_eq!(
        period_spec.format_entry(1, HourCycle::Twelve).as_deref(),
        Some("PM")
    );
    assert_eq!(period_spec.format_entry(2, HourCycle::Twelve), None);
}

#[test]
fn date_reel_shortest_delta_wraps_cyclic_and_preserves_non_cyclic() {
    let month_spec = ColumnSpec {
        kind: ColumnKind::Month,
        min: 1,
        count: 12,
        step: 1,
        cyclic: true,
        width_pt: 52.0,
        label: "Month",
    };
    let year_spec = ColumnSpec {
        kind: ColumnKind::Year,
        min: 2020,
        count: 5,
        step: 1,
        cyclic: false,
        width_pt: 62.0,
        label: "Year",
    };
    assert_eq!(shortest_delta(1, 4, year_spec), 3);
    assert_eq!(shortest_delta(4, 1, year_spec), -3);
    let empty_spec = ColumnSpec {
        count: 0,
        ..month_spec
    };
    assert_eq!(shortest_delta(2, 5, empty_spec), 3);
    assert_eq!(shortest_delta(11, 1, month_spec), 2);
    assert_eq!(shortest_delta(1, 11, month_spec), -2);
    assert_eq!(shortest_delta(0, 6, month_spec), 6);
    assert_eq!(shortest_delta(0, 7, month_spec), -5);
    assert_eq!(shortest_delta(2, 5, month_spec), 3);
}

#[component]
fn DateReelClockProbe() -> impl IntoElement {
    let ctl = DateReelController::new(DateReelValue {
        year: 2024,
        month: 1,
        day: 1,
        hour: 15,
        minute: 20,
    });
    let summary = signal(String::from("pending"));

    view().child(text(move || summary.get())).child(
        view()
            .role(AccessibilityRole::Button)
            .test_id("probe-clock")
            .on_press(move || {
                let v1 = ctl.get_value();
                let v2 = ctl.get_value_untracked();
                let p12 = ctl.format_polite(GlassDateReelMode::Time, HourCycle::Twelve);
                let p24 = ctl.format_polite(GlassDateReelMode::Time, HourCycle::TwentyFour);
                let snap5 = DateReelValue::now_snapped(5);
                let plus1h = DateReelValue::in_an_hour();
                let plus2d = DateReelValue::days_from_today_at(2, 14, 45);
                let next_mon = DateReelValue::next_monday_at(8, 30);
                summary.set(format!(
                    "eq={};p12={p12};p24={p24};snap={};h1={};d2={};mon={}",
                    v1 == v2 && v1.hour == 15,
                    snap5.to_iso(GlassDateReelMode::Datetime),
                    plus1h.to_iso(GlassDateReelMode::Datetime),
                    plus2d.to_iso(GlassDateReelMode::Datetime),
                    next_mon.to_iso(GlassDateReelMode::Datetime),
                ));
            })
            .child(text("Probe Clock")),
    )
}

#[test]
fn date_reel_controller_and_clock_presets_match_exact_timestamps() {
    let monday_2024_01_01_09_13_20 = 1_704_067_200_u64 + 9 * 3600 + 13 * 60 + 20;
    let mut config = EngineConfig::new(windowed_root::<DateReelClockProbe>());
    config.clock = Clock::manual(UNIX_EPOCH + Duration::from_secs(monday_2024_01_01_09_13_20));
    let mut app = Headless::start(config).unwrap();
    app.wait_for("pending").unwrap();

    app.press("id:probe-clock").unwrap();
    app.run_for(Duration::from_millis(1)).unwrap();
    assert!(app.shows("eq=true;p12=3:20 PM;p24=15:20;snap=2024-01-01T09:15;h1=2024-01-01T10:00;d2=2024-01-03T14:45;mon=2024-01-08T08:30"));

    let mut tuesday_cfg = EngineConfig::new(windowed_root::<DateReelClockProbe>());
    tuesday_cfg.clock =
        Clock::manual(UNIX_EPOCH + Duration::from_secs(monday_2024_01_01_09_13_20 + 86_400));
    let mut app_tue = Headless::start(tuesday_cfg).unwrap();
    app_tue.wait_for("pending").unwrap();
    app_tue.press("id:probe-clock").unwrap();
    app_tue.run_for(Duration::from_millis(1)).unwrap();
    assert!(app_tue.shows(
        "eq=true;p12=3:20 PM;p24=15:20;snap=2024-01-02T09:15;h1=2024-01-02T10:00;d2=2024-01-04T14:45;mon=2024-01-08T08:30"
    ));
}
