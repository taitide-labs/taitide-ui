use std::time::{Duration, UNIX_EPOCH};

use nsh_base::input;
use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Points, Root, Size};
use nsh_testing::Headless;

use super::*;
use crate::icons::IconName;
use crate::tokens;

#[component]
fn DialogHarness() -> impl IntoElement {
    let board_name = signal(SharedString::from("Spring launch"));
    let draft = signal(String::from("Spring launch"));
    let open = signal(false);

    view()
        .flex_1()
        .p_6()
        .gap_4()
        .child(text(move || format!("board={}", board_name.get())))
        .child(
            glass_dialog()
                .open(open)
                .trigger_reactive_label(move || board_name.get())
                .trigger_icon(IconName::Edit)
                .test_id("rename-trigger")
                .title("Rename Board")
                .description("Everyone on the team will see the new name.")
                .body(move |close| {
                    let close_submit = Rc::clone(&close);
                    input()
                        .value(move || draft.get())
                        .on_change(move |val: &str| draft.set(val.to_owned()))
                        .on_submit(move |val: &str| {
                            let trimmed = val.trim();
                            if !trimmed.is_empty() {
                                board_name.set(trimmed.to_owned().into());
                                close_submit();
                            }
                        })
                        .test_id("board-name-input")
                        .placeholder("Board name")
                        .placeholder_color(|| color(tokens::muted_foreground()))
                        .caret_color(|| color(tokens::brand()))
                        .h(px(48.0))
                        .px(px(20.0))
                        .rounded(tokens::RADIUS_PILL)
                        .bg(move || tokens::foreground().opacity(0.08))
                        .text_color(tokens::foreground)
                        .into_element()
                })
                .actions(vec![
                    DialogAction::new("Cancel").variant(DialogActionVariant::Quiet),
                    DialogAction::new("Save")
                        .variant(DialogActionVariant::Solid)
                        .on_press(move || {
                            let next = draft.get_untracked();
                            let trimmed = next.trim();
                            if !trimmed.is_empty() {
                                board_name.set(trimmed.to_owned().into());
                            }
                        }),
                ]),
        )
}

#[component]
fn AlertDialogHarness() -> impl IntoElement {
    let open = signal(true);
    let confirmed = signal(false);
    view()
        .flex_1()
        .p_6()
        .child(text(move || format!("confirmed={}", confirmed.get())))
        .child(
            glass_dialog()
                .open(open)
                .alert(true)
                .title("Delete this board?")
                .description("This cannot be undone.")
                .actions(vec![
                    DialogAction::new("Cancel"),
                    DialogAction::new("Delete")
                        .variant(DialogActionVariant::Destructive)
                        .on_press(move || confirmed.set(true)),
                ]),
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
fn dialog_opens_edits_saves_and_closes() {
    let mut app = Headless::start(desktop_config(Root::of::<DialogHarness>())).unwrap();
    app.wait_for("board=Spring launch").unwrap();

    app.press("id:rename-trigger").unwrap();
    app.wait_for("Rename Board").unwrap();
    app.wait_for("Everyone on the team will see the new name.")
        .unwrap();

    app.clear("id:board-name-input").unwrap();
    app.type_text("id:board-name-input", "Autumn release")
        .unwrap();
    app.press("Save").unwrap();

    app.wait_for("board=Autumn release").unwrap();
    app.wait_for_gone("Rename Board", Duration::from_secs(1))
        .unwrap();
}

#[test]
fn dialog_dismisses_on_backdrop_and_escape() {
    let mut app = Headless::start(desktop_config(Root::of::<DialogHarness>())).unwrap();
    app.wait_for("board=Spring launch").unwrap();

    app.press("id:rename-trigger").unwrap();
    app.wait_for("Rename Board").unwrap();

    app.press_at("id:glass-dialog-backdrop", point(px(16.0), px(16.0)))
        .unwrap();
    app.wait_for_gone("Rename Board", Duration::from_secs(1))
        .unwrap();

    app.press("id:rename-trigger").unwrap();
    app.wait_for("Rename Board").unwrap();
    app.press_key("escape").unwrap();
    app.wait_for_gone("Rename Board", Duration::from_secs(1))
        .unwrap();
}

#[test]
fn alert_dialog_ignores_backdrop_press_until_action() {
    let mut app = Headless::start(desktop_config(Root::of::<AlertDialogHarness>())).unwrap();
    app.wait_for("Delete this board?").unwrap();

    app.press_at("id:glass-dialog-backdrop", point(px(16.0), px(16.0)))
        .unwrap();
    assert!(app.screen().shows("Delete this board?"));

    app.press("Delete").unwrap();
    app.wait_for("confirmed=true").unwrap();
    app.wait_for_gone("Delete this board?", Duration::from_secs(1))
        .unwrap();
}
