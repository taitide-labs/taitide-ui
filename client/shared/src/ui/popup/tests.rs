use std::time::{Duration, UNIX_EPOCH};

use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Points, Root, Size};
use nsh_testing::Headless;

use super::*;

#[component]
fn GooeyPopupHarness() -> impl IntoElement {
    let ctrl = GlassPopupController::new(PopupMode::Gooey, false);
    let chosen = signal(SharedString::from("none"));
    view()
        .flex_1()
        .p_6()
        .gap_4()
        .child(text(move || format!("chosen={}", chosen.get())))
        .child(
            glass_popup(PopupMode::Gooey)
                .controller(ctrl)
                .trigger(text("Open Gooey"))
                .content(move || {
                    view()
                        .gap_1()
                        .child(
                            view()
                                .p_2()
                                .role(AccessibilityRole::Menuitem)
                                .on_press(move || {
                                    ctrl.on_item_select();
                                    chosen.set("alpha".into());
                                    ctrl.set_open(false);
                                })
                                .child(text("Alpha")),
                        )
                        .into_element()
                }),
        )
}

#[component]
fn MorphPopupHarness() -> impl IntoElement {
    let open = signal(false);
    view()
        .flex_1()
        .p_6()
        .gap_4()
        .child(text(move || format!("open={}", open.get())))
        .child(
            glass_popup(PopupMode::Morph)
                .open(open)
                .over(PopupOver::Center)
                .trigger(text("Open Morph"))
                .content(|| view().p_3().child(text("Morph Content")).into_element()),
        )
}

fn desktop_config(root: Root) -> EngineConfig {
    EngineConfig {
        viewport: Size::new(Points(1280.0), Points(800.0)),
        clock: Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000)),
        ..EngineConfig::new(root)
    }
}

#[test]
fn gooey_popup_opens_selects_and_closes() {
    let mut app = Headless::start(desktop_config(Root::of::<GooeyPopupHarness>())).unwrap();
    app.wait_for("Open Gooey").unwrap();
    assert!(!app.screen().shows("Alpha"));

    app.press("Open Gooey").unwrap();
    app.wait_for("Alpha").unwrap();

    app.press("Alpha").unwrap();
    app.wait_for("chosen=alpha").unwrap();
    app.wait_for_gone("Alpha", Duration::from_secs(1)).unwrap();
}

#[test]
fn morph_popup_dismisses_on_escape() {
    let mut app = Headless::start(desktop_config(Root::of::<MorphPopupHarness>())).unwrap();
    app.wait_for("open=false").unwrap();

    app.press("Open Morph").unwrap();
    app.wait_for("Morph Content").unwrap();
    app.wait_for("open=true").unwrap();

    app.press_key("escape").unwrap();
    app.wait_for_gone("Morph Content", Duration::from_secs(1))
        .unwrap();
    app.wait_for("open=false").unwrap();
}
