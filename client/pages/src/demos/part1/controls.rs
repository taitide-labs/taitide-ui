//! Live interactive showcase demos `#06` (`slider`), `#07` (`switch`), and `#08` (`checkbox`).

use nsh_core::prelude::*;
use taitide_shared::icons::IconName;
use taitide_shared::tokens;
use taitide_shared::ui::checkbox::{CheckboxShape, glass_checkbox};
use taitide_shared::ui::slider::glass_slider;
use taitide_shared::ui::switch::glass_switch;

#[component]
fn SliderDemo() -> impl IntoElement {
    view().w_full().max_w(px(384.0)).items_center().child(
        glass_slider()
            .label("Brightness")
            .default_value(40.0)
            .show_value(true)
            .start_icon(IconName::BrightnessLow)
            .end_icon(IconName::BrightnessHigh)
            .color(tokens::brand()),
    )
}

/// Renders `#06` (`slider`): `Brightness` range slider with low/high brightness icons.
pub fn render_slider_demo() -> AnyElement {
    slider_demo().into_element()
}

#[component]
fn SwitchDemo() -> impl IntoElement {
    glass_switch()
        .label("Notifications")
        .description("Banners and sounds")
        .default_checked(true)
}

/// Renders `#07` (`switch`): `Notifications` toggle switch with secondary description.
pub fn render_switch_demo() -> AnyElement {
    switch_demo().into_element()
}

#[component]
fn CheckboxDemo() -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(16.0))
        .child(
            glass_checkbox()
                .label("Remember this device")
                .shape(CheckboxShape::Rounded)
                .default_checked(true),
        )
        .child(
            glass_checkbox()
                .label("Circle")
                .shape(CheckboxShape::Circle)
                .default_checked(false),
        )
}

/// Renders `#08` (`checkbox`): stacked rounded and circle Liquid Glass checkboxes.
pub fn render_checkbox_demo() -> AnyElement {
    checkbox_demo().into_element()
}
