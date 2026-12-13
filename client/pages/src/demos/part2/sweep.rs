//! Hero demo `#20` (`sweep`): `$48.00` order checkout with radial green wave sweep to `Paid`.

use nsh_base::button;
use nsh_core::prelude::*;
use taitide_shared::icons::IconName;
use taitide_shared::sweep::WavePalette;
use taitide_shared::tokens;
use taitide_shared::ui::action_button::{GlassActionSweepConfig, glass_action_button};
use taitide_shared::ui::glass_layer::{GlassMaterial, GlassSize};

use crate::demos::stage_grid::stage_grid;

#[component]
fn SweepDemo() -> impl IntoElement {
    let paid = signal(false);
    let reset_key = signal(0_u64);

    let price_header = view().h(px(40.0)).items_center().justify_end().child(
        text(move || {
            if paid.get() {
                SharedString::from("Paid")
            } else {
                SharedString::from("$48.00")
            }
        })
        .text_size(px(36.0))
        .line_height(px(40.0))
        .letter_spacing(px(-0.9))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(tokens::foreground),
    );

    let pay_button = glass_action_button("Pay now")
        .size(GlassSize::Lg)
        .material(GlassMaterial::Tinted)
        .pending_label("Paying")
        .success_label("Paid")
        .duration_ms(600)
        .icon(IconName::ArrowUp)
        .success_tint_rgb([0.188, 0.820, 0.345])
        .success_text_color(AdaptiveColor::new(rgb(0x0a0a0a), rgb(0x0a0a0a)))
        .sweep(
            GlassActionSweepConfig::center(WavePalette::Green)
                .same_screen(true)
                .on_change(move || paid.set(true)),
        )
        .reset_key(reset_key)
        .test_id("demo-sweep-pay");

    let footer = view().h(px(40.0)).items_center().justify_start().child(
        when(
            move || paid.get(),
            move || {
                button()
                    .accessibility_label("Back to the order")
                    .test_id("demo-sweep-reset")
                    .cursor_pointer()
                    .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
                    .on_press(move || {
                        paid.set(false);
                        reset_key.update(|n| *n = n.wrapping_add(1));
                    })
                    .child(
                        tokens::text_body_sm(text("Back to the order"))
                            .underline()
                            .text_color(tokens::muted_foreground)
                            .hover(|s| s.text_color(tokens::foreground)),
                    )
            },
        )
        .otherwise(|| {
            tokens::text_body_sm(text("Two tickets, Friday at 20:00"))
                .text_color(tokens::muted_foreground)
        }),
    );

    view()
        .relative()
        .w_full()
        .min_h(px(300.0))
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(24.0))
        .child(stage_grid(13, 7, 40.0, 0.0))
        .child(price_header)
        .child(pay_button)
        .child(footer)
}

/// Renders the live `Sweep` hero stage.
pub fn render() -> AnyElement {
    sweep_demo().into_element()
}
