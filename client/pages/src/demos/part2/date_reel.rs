//! Hero demo `#19` (`date-reel`): `GlassDateReel` with three colored preset pills and polite readout.

use nsh_core::prelude::*;
use taitide_shared::tokens;
use taitide_shared::ui::button::glass_button;
use taitide_shared::ui::date_reel::{
    DateReelController, DateReelValue, GlassDateReelMode, HourCycle, glass_date_reel,
};
use taitide_shared::ui::glass_layer::{GlassMaterial, GlassSize};

#[component]
fn DateReelDemo() -> impl IntoElement {
    let ctl = DateReelController::new(DateReelValue::days_from_today_at(1, 9, 0));

    let presets = view()
        .flex_row()
        .flex_wrap()
        .justify_center()
        .gap_2()
        .child(
            glass_button("In an hour")
                .size(GlassSize::Sm)
                .material(GlassMaterial::Tinted)
                .tint_rgb(tokens::hex_rgb(0xff6b00))
                .test_id("demo-date-reel-hour")
                .on_press(move || ctl.set_value(DateReelValue::in_an_hour())),
        )
        .child(
            glass_button("Tomorrow, 9:00")
                .size(GlassSize::Sm)
                .material(GlassMaterial::Clear)
                .test_id("demo-date-reel-tomorrow")
                .on_press(move || ctl.set_value(DateReelValue::days_from_today_at(1, 9, 0))),
        )
        .child(
            glass_button("Monday, 9:00")
                .size(GlassSize::Sm)
                .material(GlassMaterial::Tinted)
                .tint_rgb(tokens::hex_rgb(0xa855f7))
                .test_id("demo-date-reel-monday")
                .on_press(move || ctl.set_value(DateReelValue::next_monday_at(9, 0))),
        );

    view()
        .w_full()
        .min_h(px(340.0))
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(20.0))
        .child(
            glass_date_reel()
                .controller(ctl)
                .mode(GlassDateReelMode::Datetime)
                .minute_step(5)
                .accessibility_label("Send at"),
        )
        .child(presets)
        .child(
            view().h(px(20.0)).items_center().justify_center().child(
                tokens::text_body_sm(text(move || {
                    ctl.format_polite(GlassDateReelMode::Datetime, HourCycle::Twelve)
                }))
                .text_color(tokens::muted_foreground),
            ),
        )
}

/// Renders the live `Date Reel` hero stage.
pub fn render() -> AnyElement {
    date_reel_demo().into_element()
}
