use std::time::{Duration, UNIX_EPOCH};

use nsh_core::prelude::*;
use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

use super::{GlassTabOption, glass_tabs};
use crate::ui::glass_layer::GlassSize;

#[component]
fn TabsHarness() -> impl IntoElement {
    let range = signal(SharedString::from("week"));
    let changes = signal(0_u32);
    view()
        .gap_3()
        .p_4()
        .child(text(move || format!("range={}", range.get())))
        .child(text(move || format!("changes={}", changes.get())))
        .child(
            glass_tabs(
                vec![
                    GlassTabOption::new("day", "Day"),
                    GlassTabOption::new("week", "Week"),
                    GlassTabOption::new("month", "Month"),
                    GlassTabOption::new("year", "Year"),
                ],
                range,
            )
            .accessibility_label("Range")
            .size(GlassSize::Lg)
            .test_id("range-tabs")
            .on_change(move |_: &SharedString| changes.update(|c| *c += 1)),
        )
}

#[test]
fn tabs_switches_selection_and_exposes_tab_semantics() {
    let mut app = Headless::start(EngineConfig {
        clock: Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000)),
        ..EngineConfig::new(Root::of::<TabsHarness>())
    })
    .unwrap();
    app.wait_for("range=week").unwrap();
    assert_eq!(app.screen().count("role:tab").unwrap(), 4);
    assert!(app.screen().selected("role:tab[Week]").unwrap());

    app.press("role:tab[Year]").unwrap();
    app.wait_for("range=year").unwrap();
    assert!(app.screen().selected("role:tab[Year]").unwrap());
    assert!(app.screen().shows("changes=1"));

    app.press("role:tab[Day]").unwrap();
    app.wait_for("range=day").unwrap();
    assert!(app.screen().selected("role:tab[Day]").unwrap());
    assert!(app.screen().shows("changes=2"));
}
