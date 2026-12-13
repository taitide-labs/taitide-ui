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
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(app.shows("Event created"));
    assert!(app.shows("count=1"));

    app.press("Undo").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(app.shows("undone=1"));
    assert!(app.shows("count=0"));
}

#[test]
fn toast_stack_expands_pauses_timer_and_clears() {
    let mut app = Headless::start(manual_desktop_config(Root::of::<ToastHarness>())).unwrap();
    app.wait_for("count=0").unwrap();

    app.press("id:notify-btn").unwrap();
    app.press("id:notify-btn").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(app.shows("count=2"));
    assert!(app.shows("Message sent"));

    app.press("Message sent").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(app.shows("expanded=true"));
    assert!(app.shows("Notifications"));
    assert!(app.shows("Show less"));

    app.run_for(Duration::from_secs(6)).unwrap();
    assert!(app.screen().shows("Message sent"));
    assert!(app.screen().shows("count=2"));

    app.press("id:toast-show-less").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(app.shows("expanded=false"));

    app.press("Message sent").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(app.shows("expanded=true"));
    app.press("id:toast-clear-all").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(app.shows("count=0"));
    assert!(app.shows("expanded=false"));
}

#[test]
fn toast_auto_dismisses_after_five_seconds_when_collapsed() {
    let mut app = Headless::start(manual_desktop_config(Root::of::<ToastHarness>())).unwrap();
    app.wait_for("count=0").unwrap();

    app.press("id:notify-btn").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(app.shows("Event created"));
    assert!(app.shows("count=1"));

    app.run_for(Duration::from_secs(6)).unwrap();
    assert!(app.shows("count=0"));
}

#[test]
fn toast_individual_dismiss_button_removes_toast() {
    let mut app = Headless::start(manual_desktop_config(Root::of::<ToastHarness>())).unwrap();
    app.wait_for("count=0").unwrap();

    app.press("id:notify-btn").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(app.shows("Event created"));
    assert!(app.shows("count=1"));

    app.press("label:Dismiss Event created").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(app.shows("count=0"));
}

#[component]
fn ToastApiProbe() -> impl IntoElement {
    let store = ToastStore::new();
    let probe = signal(String::from("idle"));

    sweep_root(move || {
        view()
            .child(text(move || probe.get()))
            .child(
                view()
                    .role(AccessibilityRole::Button)
                    .test_id("run-probe")
                    .on_press(move || {
                        store.set_viewport_width(0.0);
                        let w0 = store.viewport_width.get_untracked();
                        store.set_viewport_width(-50.0);
                        let w_neg = store.viewport_width.get_untracked();
                        store.set_viewport_width(920.0);
                        let w_pos = store.viewport_width.get_untracked();

                        store.set_gather(false);
                        let g_off = store.gather_enabled.get_untracked();
                        store.set_gather(true);
                        let g_on = store.gather_enabled.get_untracked();

                        let id1 = store.show("One");
                        let m1 = store.total_mounted();
                        store.toggle_expanded();
                        let exp_single = store.is_expanded();

                        let id2 = store.show("Two");
                        let id3 = store.show("Three");
                        store.toggle_expanded();
                        let exp_three = store.is_expanded();
                        store.toggle_expanded();
                        let exp_toggled_off = store.is_expanded();
                        store.set_expanded(true);
                        let exp_reopen = store.is_expanded();

                        store.dismiss(id3);
                        let exp_after_two = store.is_expanded();
                        let cnt_after_two = store.count();

                        store.dismiss_newest();
                        let exp_after_one = store.is_expanded();
                        let cnt_after_one = store.count();

                        store.dismiss(id1);
                        let cnt_after_zero = store.count();
                        let m_exiting = store.total_mounted();

                        probe.set(format!(
                            "w={w0:.0}/{w_neg:.0}/{w_pos:.0};g={g_off}/{g_on};ids={id1},{id2},{id3};m={m1}/{m_exiting};exp={exp_single}/{exp_three}/{exp_toggled_off}/{exp_reopen}/{exp_after_two}/{exp_after_one};cnt={cnt_after_two}/{cnt_after_one}/{cnt_after_zero}"
                        ));
                    })
                    .child(text("Probe")),
            )
            .child(glass_toaster(store).title("Notifications"))
    })
}

#[test]
fn toast_store_api_and_motion_contracts_are_exact() {
    let motion = glass_toast_motion();
    assert_eq!(motion.duration, Duration::from_millis(360));
    assert_eq!(motion.exit_duration, Duration::from_millis(160));
    assert_eq!(motion.collapsed_peek, px(COLLAPSED_PEEK_PT));
    assert_eq!(motion.expanded_gap, px(TOAST_GAP_PT));
    assert!((motion.collapsed_scale_step - COLLAPSED_SCALE_STEP).abs() < 1e-6);
    assert_eq!(motion.collapsed_visible, COLLAPSED_VISIBLE);

    let mut app = Headless::start(manual_desktop_config(Root::of::<ToastApiProbe>())).unwrap();
    app.wait_for("idle").unwrap();
    app.press("id:run-probe").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(app.shows("w=1440/1440/920;g=false/true;ids=1,2,3;m=1/3;exp=false/true/false/true/true/false;cnt=2/1/0"));
}
