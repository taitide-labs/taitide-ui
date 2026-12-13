use std::time::{Duration, SystemTime};

use nsh_engine::{Clock, EngineConfig, Points, Root, Size};
use nsh_testing::Headless;

use super::*;
use crate::sweep::sweep_root;

#[component]
fn ToastHarness() -> impl IntoElement {
    let store = ToastStore::new();
    let undone = signal(0_u32);
    let seq = signal(0_u32);

    sweep_root(move || {
        view()
            .flex_1()
            .p_6()
            .gap_4()
            .child(text(move || format!("undone={}", undone.get())))
            .child(text(move || format!("count={}", store.count())))
            .child(text(move || format!("expanded={}", store.is_expanded())))
            .child(
                view()
                    .p_3()
                    .role(AccessibilityRole::Button)
                    .test_id("notify-btn")
                    .on_press(move || {
                        let idx = seq.get_untracked();
                        seq.set(idx + 1);
                        let title = match idx % 3 {
                            0 => "Event created",
                            1 => "Message sent",
                            _ => "Invoice sent",
                        };
                        let desc = match idx % 3 {
                            0 => "Friday, June 12 at 10:00",
                            1 => "To the whole design team",
                            _ => "Inès Moreau · $240.00",
                        };
                        store.push(ToastInput::new(title).description(desc).action(
                            ToastAction::new("Undo").on_press(move || {
                                undone.update(|n| *n += 1);
                            }),
                        ));
                    })
                    .child(text("Notify")),
            )
            .child(glass_toaster(store).title("Notifications"))
    })
}

fn manual_desktop_config(root: Root) -> EngineConfig {
    EngineConfig {
        viewport: Size::new(Points(1440.0), Points(900.0)),
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(root)
    }
}

#[test]
fn toast_pushes_runs_undo_action_and_dismisses() {
    let mut app = Headless::start(manual_desktop_config(Root::of::<ToastHarness>())).unwrap();
    app.wait_for("count=0").unwrap();

    app.press("id:notify-btn").unwrap();
    app.wait_for("Event created").unwrap();
    app.wait_for("count=1").unwrap();

    app.press("Undo").unwrap();
    app.wait_for("undone=1").unwrap();
    app.wait_for("count=0").unwrap();
}

#[test]
fn toast_stack_expands_pauses_timer_and_clears() {
    let mut app = Headless::start(manual_desktop_config(Root::of::<ToastHarness>())).unwrap();
    app.wait_for("count=0").unwrap();

    app.press("id:notify-btn").unwrap();
    app.press("id:notify-btn").unwrap();
    app.wait_for("count=2").unwrap();
    app.wait_for("Message sent").unwrap();

    app.press("Message sent").unwrap();
    app.wait_for("expanded=true").unwrap();
    app.wait_for("Notifications").unwrap();
    app.wait_for("Show less").unwrap();

    app.run_for(Duration::from_secs(6)).unwrap();
    assert!(app.screen().shows("Message sent"));
    assert!(app.screen().shows("count=2"));

    app.press("id:toast-show-less").unwrap();
    app.wait_for("expanded=false").unwrap();

    app.press("Message sent").unwrap();
    app.wait_for("expanded=true").unwrap();
    app.press("id:toast-clear-all").unwrap();
    app.wait_for("count=0").unwrap();
    app.wait_for("expanded=false").unwrap();
}

#[test]
fn toast_auto_dismisses_after_five_seconds_when_collapsed() {
    let mut app = Headless::start(manual_desktop_config(Root::of::<ToastHarness>())).unwrap();
    app.wait_for("count=0").unwrap();

    app.press("id:notify-btn").unwrap();
    app.wait_for("Event created").unwrap();
    app.wait_for("count=1").unwrap();

    app.run_for(Duration::from_secs(6)).unwrap();
    app.wait_for("count=0").unwrap();
}

#[test]
fn toast_individual_dismiss_button_removes_toast() {
    let mut app = Headless::start(manual_desktop_config(Root::of::<ToastHarness>())).unwrap();
    app.wait_for("count=0").unwrap();

    app.press("id:notify-btn").unwrap();
    app.wait_for("Event created").unwrap();
    app.wait_for("count=1").unwrap();

    app.press("label:Dismiss Event created").unwrap();
    app.wait_for("count=0").unwrap();
}
