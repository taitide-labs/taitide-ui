use std::time::{Duration, SystemTime};

use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Environment, Idiom, Os, Points, Root, Size};
use nsh_testing::{DragOptions, Headless, windowed_root};
use taitide_shared::sweep::sweep_root;

use super::render_demo;

fn desktop_config(root: Root) -> EngineConfig {
    EngineConfig {
        viewport: Size::new(Points(1280.0), Points(800.0)),
        environment: Environment {
            os: Os::MacOs,
            idiom: Idiom::Desktop,
            ..Environment::default()
        },
        ..EngineConfig::new(root)
    }
}

fn manual_clock_config(root: Root) -> EngineConfig {
    EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..desktop_config(root)
    }
}

fn render_required(slug: &'static str) -> AnyElement {
    render_demo(slug).unwrap_or_else(|| panic!("missing demo for {slug}"))
}

#[component]
fn ButtonDemoHost() -> impl IntoElement {
    view().w_full().p_6().child(render_required("button"))
}

#[component]
fn ActionButtonDemoHost() -> impl IntoElement {
    sweep_root(move || {
        view()
            .w_full()
            .p_6()
            .child(render_required("action-button"))
    })
}

#[component]
fn TabsDemoHost() -> impl IntoElement {
    view().w_full().p_6().child(render_required("tabs"))
}

#[component]
fn BadgeDemoHost() -> impl IntoElement {
    view().w_full().p_6().child(render_required("badge"))
}

#[component]
fn SlideDemoHost() -> impl IntoElement {
    view()
        .w_full()
        .p_6()
        .child(render_required("slide-to-confirm"))
}

#[component]
fn CardDemoHost() -> impl IntoElement {
    view().w_full().p_6().child(render_required("card"))
}

#[component]
fn SliderDemoHost() -> impl IntoElement {
    view().w_full().p_6().child(render_required("slider"))
}

#[component]
fn SwitchDemoHost() -> impl IntoElement {
    view().w_full().p_6().child(render_required("switch"))
}

#[component]
fn CheckboxDemoHost() -> impl IntoElement {
    view().w_full().p_6().child(render_required("checkbox"))
}

#[component]
fn SelectDemoHost() -> impl IntoElement {
    view().w_full().p_6().child(render_required("select"))
}

#[component]
fn ButtonGroupDemoHost() -> impl IntoElement {
    view().w_full().p_6().child(render_required("button-group"))
}

#[test]
fn demo_00_button_toggles_play_and_pause() {
    let mut app = Headless::start(desktop_config(windowed_root::<ButtonDemoHost>())).unwrap();
    app.wait_for("Play").unwrap();
    app.press("id:demo-button-play").unwrap();
    app.wait_for("Pause").unwrap();
    app.press("id:demo-button-play").unwrap();
    app.wait_for("Play").unwrap();
}

#[test]
fn demo_01_action_button_deploys_and_resets() {
    let mut app =
        Headless::start(manual_clock_config(windowed_root::<ActionButtonDemoHost>())).unwrap();
    app.wait_for("Deploy to production").unwrap();
    app.wait_for("Start over").unwrap();

    app.press("id:demo-action-deploy").unwrap();
    app.run_for(Duration::from_millis(1600)).unwrap();
    app.wait_for("Deployed").unwrap();

    app.press("id:demo-action-reset").unwrap();
    app.wait_for("Deploy to production").unwrap();
}

#[test]
fn demo_02_tabs_updates_counter_and_caption() {
    let mut app = Headless::start(desktop_config(windowed_root::<TabsDemoHost>())).unwrap();
    app.wait_for("Distance this week").unwrap();
    app.wait_for("label:52.1 km").unwrap();

    app.press("Year").unwrap();
    app.wait_for("Distance this year").unwrap();
    app.wait_for("label:2,480 km").unwrap();

    app.press("Day").unwrap();
    app.wait_for("Distance this day").unwrap();
    app.wait_for("label:8.4 km").unwrap();

    app.press("Month").unwrap();
    app.wait_for("Distance this month").unwrap();
    app.wait_for("label:214 km").unwrap();
}

#[test]
fn demo_03_badge_mounts_and_handles_card_hover() {
    let mut app = Headless::start(desktop_config(windowed_root::<BadgeDemoHost>())).unwrap();
    app.wait_for("Aralık").unwrap();
    app.wait_for("Sliders, switches and checkboxes, now in liquid glass.")
        .unwrap();
    assert!(app.screen().matches("id:demo-badge-pill").unwrap());

    app.hover("id:demo-badge-card").unwrap();
    assert!(app.screen().matches("id:demo-badge-pill").unwrap());
}

#[test]
fn demo_04_slide_to_confirm_snoozes_and_confirms_with_auto_reset() {
    let mut app = Headless::start(manual_clock_config(windowed_root::<SlideDemoHost>())).unwrap();
    app.wait_for("Time to").unwrap();
    app.wait_for("wake up").unwrap();
    app.wait_for("18:08").unwrap();
    app.wait_for("Snooze").unwrap();
    app.wait_for("Slide to stop").unwrap();

    app.press("id:demo-slide-snooze").unwrap();
    app.wait_for("Snoozed").unwrap();
    app.run_for(Duration::from_millis(1700)).unwrap();
    app.wait_for("Snooze").unwrap();

    app.drag(
        "id:demo-slide-confirm",
        point(px(240.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("Stopped").unwrap();

    app.run_for(Duration::from_millis(2700)).unwrap();
    app.wait_for("Slide to stop").unwrap();
}

#[test]
fn demo_05_card_renders_weather_frosted_card() {
    let mut app = Headless::start(desktop_config(windowed_root::<CardDemoHost>())).unwrap();
    app.wait_for("Istanbul").unwrap();
    app.wait_for("16°").unwrap();
    app.wait_for("Cloudy").unwrap();
    app.wait_for("H:19° L:15°").unwrap();
    assert!(app.screen().matches("id:demo-card-weather").unwrap());
}

#[test]
fn demo_06_slider_updates_brightness() {
    let mut app = Headless::start(desktop_config(windowed_root::<SliderDemoHost>())).unwrap();
    app.wait_for("Brightness").unwrap();
    app.wait_for("40").unwrap();

    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    app.wait_for("41").unwrap();

    app.drag(
        "role:adjustable",
        point(px(60.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    assert!(!app.shows("41"));
}

#[test]
fn demo_07_switch_toggles_notifications() {
    let mut app = Headless::start(desktop_config(windowed_root::<SwitchDemoHost>())).unwrap();
    app.wait_for("Notifications").unwrap();
    app.wait_for("Banners and sounds").unwrap();
    assert!(app.screen().matches("role:switch").unwrap());

    app.press("role:switch").unwrap();
    app.press("role:switch").unwrap();
    assert!(app.screen().shows("Notifications"));
}

#[test]
fn demo_08_checkbox_toggles_rounded_and_circle() {
    let mut app = Headless::start(desktop_config(windowed_root::<CheckboxDemoHost>())).unwrap();
    app.wait_for("Remember this device").unwrap();
    app.wait_for("Circle").unwrap();

    app.press("Remember this device").unwrap();
    app.press("Circle").unwrap();
    assert!(app.screen().shows("Remember this device"));
    assert!(app.screen().shows("Circle"));
}

#[test]
fn demo_09_select_opens_picks_option_and_disables_pickup() {
    let mut app = Headless::start(desktop_config(windowed_root::<SelectDemoHost>())).unwrap();
    app.wait_for("Delivery").unwrap();
    app.wait_for("Choose a speed").unwrap();

    app.press("id:demo-select-delivery").unwrap();
    app.wait_for("Express").unwrap();
    app.wait_for("Pickup (closed today)").unwrap();
    assert!(
        !app.screen()
            .enabled("role:option[Pickup (closed today)]")
            .unwrap()
    );

    app.press("Express").unwrap();
    app.wait_for_gone("Same day", Duration::from_secs(1))
        .unwrap();
    assert!(app.screen().shows("Express"));
}

#[test]
fn demo_10_button_group_reveals_labels_and_opens_overflow_menu() {
    let mut app = Headless::start(desktop_config(windowed_root::<ButtonGroupDemoHost>())).unwrap();
    app.wait_for("id:demo-bg-back").unwrap();
    assert!(app.screen().matches("id:demo-button-group-bar").unwrap());
    assert!(!app.screen().shows("Back"));
    assert!(!app.screen().shows("Snooze"));

    app.hover("id:demo-bg-back").unwrap();
    app.wait_for("Back").unwrap();

    app.hover("id:demo-bg-snooze").unwrap();
    app.wait_for("Snooze").unwrap();

    app.press("id:demo-bg-more").unwrap();
    app.wait_for("Mark as read").unwrap();
    app.wait_for("Add label").unwrap();
    app.wait_for("Mute thread").unwrap();
    app.wait_for("Delete").unwrap();

    app.press("Mark as read").unwrap();
    app.wait_for_gone("Mute thread", Duration::from_secs(1))
        .unwrap();
}

#[test]
fn dispatcher_returns_none_for_unhandled_slugs() {
    assert!(render_demo("dropdown-menu").is_none());
    assert!(render_demo("unknown-slug").is_none());
}
