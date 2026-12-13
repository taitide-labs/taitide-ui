//! Hero demo `#16` (`dialog`): lock-icon trigger opening a dimmed frosted rename modal.

use std::rc::Rc;

use nsh_core::prelude::*;
use taitide_shared::icons::IconName;
use taitide_shared::ui::dialog::{DialogAction, DialogActionVariant, glass_dialog};
use taitide_shared::ui::input::{GlassInputSize, glass_input};

use crate::demos::stage_grid::stage_grid;

#[component]
fn DialogDemo() -> impl IntoElement {
    let board_name = signal(SharedString::from("Spring launch"));
    let draft = signal(String::from("Spring launch"));
    let open = signal(false);

    view()
        .relative()
        .w_full()
        .min_h(px(300.0))
        .items_center()
        .justify_center()
        .child(stage_grid(13, 7, 40.0, 0.0))
        .child(
            glass_dialog()
                .open(open)
                .trigger_reactive_label(move || board_name.get())
                .trigger_icon(IconName::Lock)
                .test_id("demo-dialog-trigger")
                .title("Rename Board")
                .description("Everyone on the team will see the new name.")
                .on_open_change(move |is_open| {
                    if is_open {
                        draft.set(board_name.get_untracked().to_string());
                    }
                })
                .body(move |close| {
                    let close_submit = Rc::clone(&close);
                    glass_input()
                        .size(GlassInputSize::Lg)
                        .clearable(false)
                        .placeholder("Board name")
                        .accessibility_label("Board name")
                        .value(draft)
                        .on_change(move |val| draft.set(val))
                        .on_submit(move |val| {
                            let trimmed = val.trim();
                            if !trimmed.is_empty() {
                                board_name.set(trimmed.to_owned().into());
                                close_submit();
                            }
                        })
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

/// Renders the live `Dialog` hero stage.
pub fn render() -> AnyElement {
    dialog_demo().into_element()
}
