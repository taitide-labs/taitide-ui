//! Hero demo `#18` (`toast`): `Notify` pill driving the global top-right `GlassToaster` stack.

use nsh_core::prelude::*;
use taitide_shared::icons::IconName;
use taitide_shared::ui::button::{IconPosition, glass_button};
use taitide_shared::ui::glass_layer::GlassSize;
use taitide_shared::ui::toast::{ToastAction, ToastInput, ToastStore, ToastTone, glass_toaster};

use crate::demos::stage_grid::stage_grid;

fn next_toast(seq: usize) -> ToastInput {
    match seq % 4 {
        0 => ToastInput::new("Message sent")
            .description("To the whole design team")
            .action(ToastAction::new("Undo")),
        1 => ToastInput::new("Event created")
            .description("Friday, June 12 at 10:00")
            .action(ToastAction::new("Undo")),
        2 => ToastInput::new("Hollis joined the board").tone(ToastTone::Success),
        _ => ToastInput::new("Invoice sent")
            .description("Inès Moreau · $240.00")
            .action(ToastAction::new("Undo")),
    }
}

#[component]
fn ToastDemo() -> impl IntoElement {
    let context_store = use_context::<ToastStore>();
    let (store, owns_toaster) = match context_store {
        Some(existing) => (existing, false),
        None => (ToastStore::new(), true),
    };
    let seq = signal(0_usize);

    view()
        .relative()
        .w_full()
        .min_h(px(300.0))
        .items_center()
        .justify_center()
        .child(stage_grid(13, 7, 40.0, 0.0))
        .child(
            glass_button("Notify")
                .size(GlassSize::Lg)
                .icon(IconName::Bell)
                .icon_position(IconPosition::Start)
                .test_id("demo-toast-notify")
                .on_press(move || {
                    let idx = seq.get_untracked();
                    seq.set(idx.wrapping_add(1));
                    let _ = store.push(next_toast(idx));
                }),
        )
        .when(owns_toaster, |v| {
            v.child(glass_toaster(store).title("Notifications"))
        })
}

/// Renders the live `Toast` hero stage.
pub fn render() -> AnyElement {
    toast_demo().into_element()
}
