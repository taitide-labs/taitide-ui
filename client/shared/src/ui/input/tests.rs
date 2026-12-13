use std::time::{Duration, UNIX_EPOCH};

use nsh_core::{platform::Os, time::Clock};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

use super::*;
use crate::icons::{IconName, icon};

#[component]
fn InputHost() -> impl IntoElement {
    let email = signal(String::new());
    let invalid = signal(false);
    let shake_seq = signal(0_u64);
    let follow = animated_value(0.0);
    let status = signal("Idle");

    view()
        .p_6()
        .gap_4()
        .child(
            glass_input()
                .size(GlassInputSize::Lg)
                .placeholder("you@example.com")
                .value(email)
                .invalid(invalid)
                .shake_seq(shake_seq)
                .start(icon(IconName::Mail, 16.0))
                .on_change(move |next: String| {
                    email.set(next.clone());
                    if !next.is_empty() {
                        invalid.set(false);
                    }
                })
                .on_submit(move |val: String| {
                    if val.contains('@') {
                        invalid.set(false);
                        status.set("Subscribed");
                    } else {
                        invalid.set(true);
                        shake_seq.update(|s| *s += 1);
                    }
                }),
        )
        .child(
            glass_input_error("Enter a valid email address.")
                .shown(invalid)
                .trigger_seq(shake_seq)
                .on_shown_change(move |shown: bool| {
                    animate_follow_offset(&follow, shown);
                }),
        )
        .child(
            view()
                .bind_translate_y(&follow)
                .role(AccessibilityRole::Button)
                .on_press(move || {
                    let v = email.get_untracked();
                    if v.contains('@') {
                        invalid.set(false);
                        status.set("Subscribed");
                    } else {
                        invalid.set(true);
                        shake_seq.update(|s| *s += 1);
                    }
                })
                .child(text(move || {
                    if invalid.get() {
                        "Invalid"
                    } else {
                        status.get()
                    }
                })),
        )
        .child(text(move || format!("Value: {}", email.get())))
}

#[test]
fn input_typing_and_clear_droplet_works() {
    let mut config = EngineConfig::new(windowed_root::<InputHost>());
    config.environment.os = Os::MacOs;
    config.clock = Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000));
    let mut app = Headless::start(config).unwrap();
    app.wait_for("Value: ").unwrap();

    app.type_text("you@example.com", "hollis").unwrap();
    app.wait_for("Value: hollis").unwrap();

    app.press("label:Clear").unwrap();
    app.wait_for("Value: ").unwrap();
}

#[test]
fn input_validation_shows_and_auto_hides_error_pill() {
    let mut config = EngineConfig::new(windowed_root::<InputHost>());
    config.environment.os = Os::MacOs;
    config.clock = Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000));
    let mut app = Headless::start(config).unwrap();
    app.wait_for("Idle").unwrap();

    app.press("Idle").unwrap();
    app.wait_for("Enter a valid email address.").unwrap();

    app.fast_forward(Duration::from_millis(2400)).unwrap();
    app.wait_for_gone("Enter a valid email address.", Duration::from_secs(2))
        .unwrap();

    app.type_text("you@example.com", "a@b.com").unwrap();
    app.press("Idle").unwrap();
    app.wait_for("Subscribed").unwrap();
}
