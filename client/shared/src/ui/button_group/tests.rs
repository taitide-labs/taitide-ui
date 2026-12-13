use std::time::{Duration, UNIX_EPOCH};

use nsh_core::prelude::*;
use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Environment, Idiom, Os};
use nsh_testing::{Headless, windowed_root};

use super::{GlassButtonGroupItem, glass_button_group, glass_button_group_bar};
use crate::icons::IconName;
use crate::tokens::hex_rgb;
use crate::ui::glass_layer::GlassMaterial;

#[component]
fn ButtonGroupHarness() -> impl IntoElement {
    let last_action = signal(SharedString::from("none"));
    view()
        .gap_3()
        .p_4()
        .child(text(move || format!("action={}", last_action.get())))
        .child(
            glass_button_group_bar()
                .accessibility_label("Message")
                .group(
                    glass_button_group().tint_rgb(hex_rgb(0x171717)).item(
                        GlassButtonGroupItem::icon(IconName::ArrowLeft, "Back")
                            .reveal("Back")
                            .test_id("back-item")
                            .on_press(move || last_action.set("back".into())),
                    ),
                )
                .group(
                    glass_button_group()
                        .item(
                            GlassButtonGroupItem::icon(IconName::Archive, "Archive")
                                .reveal("Archive")
                                .always_open(true)
                                .test_id("archive-item")
                                .on_press(move || last_action.set("archive".into())),
                        )
                        .separator()
                        .item(
                            GlassButtonGroupItem::icon(IconName::Flag, "Report")
                                .reveal("Report")
                                .always_open(true)
                                .test_id("report-item")
                                .on_press(move || last_action.set("report".into())),
                        ),
                )
                .group(
                    glass_button_group().material(GlassMaterial::Clear).item(
                        GlassButtonGroupItem::icon(IconName::Clock, "Snooze")
                            .reveal("Snooze")
                            .test_id("snooze-item")
                            .on_press(move || last_action.set("snooze".into())),
                    ),
                ),
        )
}

#[test]
fn button_group_triggers_actions_and_reveals_label_on_hover() {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::MacOs,
            idiom: Idiom::Desktop,
            ..Environment::default()
        },
        clock: Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000)),
        ..EngineConfig::new(windowed_root::<ButtonGroupHarness>())
    })
    .unwrap();
    app.wait_for("action=none").unwrap();
    assert!(app.screen().shows("Archive"));
    assert!(app.screen().shows("Report"));
    assert!(!app.screen().shows("Snooze"));

    app.hover("id:snooze-item").unwrap();
    app.wait_for("Snooze").unwrap();

    app.press("id:archive-item").unwrap();
    app.wait_for("action=archive").unwrap();

    app.press("id:back-item").unwrap();
    app.wait_for("action=back").unwrap();
}
