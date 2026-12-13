//! Hero demo `#12` (`popover`): `Remind me` button unfolding in place with time options.

use nsh_core::prelude::*;
use taitide_shared::icons::IconName;
use taitide_shared::ui::popover::{GlassPopover, PopoverAction};

use crate::demos::stage_grid::stage_grid;

#[component]
fn PopoverDemo() -> impl IntoElement {
    let picked = signal(None::<SharedString>);

    let actions = vec![
        PopoverAction::new("In an hour")
            .icon(IconName::AlarmClock)
            .on_press(move || picked.set(Some("In an hour".into()))),
        PopoverAction::new("Tonight at 8")
            .icon(IconName::Moon)
            .on_press(move || picked.set(Some("Tonight at 8".into()))),
        PopoverAction::new("Tomorrow morning")
            .icon(IconName::Sun)
            .on_press(move || picked.set(Some("Tomorrow morning".into()))),
    ];

    view()
        .relative()
        .w_full()
        .min_h(px(300.0))
        .items_center()
        .justify_center()
        .child(stage_grid(13, 7, 40.0, 0.0))
        .child(
            GlassPopover::reactive(move || picked.get().unwrap_or_else(|| "Remind me".into()))
                .trigger_icon(IconName::AlarmClock)
                .title("Remind me")
                .description("We will send one notification, then leave you alone.")
                .actions(actions)
                .test_id("demo-popover"),
        )
}

/// Renders the live `Popover` hero stage.
pub fn render() -> AnyElement {
    popover_demo().into_element()
}
