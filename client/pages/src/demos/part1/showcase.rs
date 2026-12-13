//! Live interactive showcase demos `#03` (`badge`), `#04` (`slide-to-confirm`), and `#05` (`card`).

use std::time::Duration;

use nsh_base::button;
use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;
use taitide_shared::icons::{IconName, icon, svg_data_uri};
use taitide_shared::tokens;
use taitide_shared::ui::badge::GlassBadge;
use taitide_shared::ui::card::glass_card;
use taitide_shared::ui::glass_layer::GlassSize;
use taitide_shared::ui::slide_to_confirm::glass_slide_to_confirm;

const MARQUEE_COLORS: [u32; 6] = [0x0a84ff, 0xff6b3d, 0x30d158, 0xff375f, 0xffd60a, 0xbf5af2];
const PILL_WIDTH_PT: f32 = 96.0;
const PILL_HEIGHT_PT: f32 = 48.0;
const PILL_GAP_PT: f32 = 12.0;
const HALF_PILL_COUNT: usize = 12;
const HALF_TRACK_WIDTH_PT: f32 = HALF_PILL_COUNT as f32 * (PILL_WIDTH_PT + PILL_GAP_PT);

fn badge_card_border() -> AdaptiveColor {
    AdaptiveColor::new(
        Rgba {
            r: 0.04,
            g: 0.04,
            b: 0.04,
            a: 0.15,
        },
        Rgba {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.20,
        },
    )
}

#[component]
fn BadgeDemo() -> impl IntoElement {
    let card_hovered = signal(false);

    view()
        .relative()
        .w_full()
        .max_w(px(320.0))
        .p(px(24.0))
        .rounded(tokens::RADIUS_TILE)
        .border_1()
        .border_color(badge_card_border)
        .test_id("demo-badge-card")
        .on_mouse_enter(move |_: &MouseEvent| card_hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| card_hovered.set(false))
        .child(
            text("Aralık")
                .text_size(px(24.0))
                .line_height(px(30.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tokens::foreground),
        )
        .child(
            tokens::text_body_sm(text(
                "Sliders, switches and checkboxes, now in liquid glass.",
            ))
            .mt_2()
            .line_height(px(22.0))
            .text_color(tokens::muted_foreground),
        )
        .child(
            view().absolute().top(px(-10.0)).right(px(-10.0)).child(
                GlassBadge::new("New")
                    .tint_rgb(tokens::hex_rgb(0xea580c))
                    .hovered_signal(card_hovered)
                    .test_id("demo-badge-pill"),
            ),
        )
}

/// Renders `#03` (`badge`): bordered `Aralık` card with hover-accelerated orange `GlassBadge`.
pub fn render_badge_demo() -> AnyElement {
    badge_demo().into_element()
}

fn alarm_clock_header() -> View {
    let title_row = view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(icon(IconName::AlarmClock, 18.0).text_color(tokens::muted_foreground))
        .child(
            view()
                .flex_row()
                .items_baseline()
                .gap(px(4.0))
                .child(
                    text("Time to")
                        .text_size(px(17.0))
                        .line_height(px(22.0))
                        .font_weight(FontWeight::LIGHT)
                        .text_color(tokens::muted_foreground),
                )
                .child(
                    text("wake up")
                        .text_size(px(17.0))
                        .line_height(px(22.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(tokens::foreground),
                ),
        );

    view()
        .flex_col()
        .items_center()
        .gap(px(4.0))
        .child(title_row)
        .child(
            text("18:08")
                .text_size(px(44.0))
                .line_height(px(50.0))
                .letter_spacing(px(-1.2))
                .font_weight(FontWeight::BOLD)
                .text_color(tokens::foreground),
        )
}

fn snooze_button() -> impl IntoElement {
    let snoozed = signal(false);
    let reset_task = stored(None::<Spawned<()>>);

    button()
        .test_id("demo-slide-snooze")
        .accessibility_label(move || {
            if snoozed.get() {
                SharedString::from("Snoozed")
            } else {
                SharedString::from("Snooze")
            }
        })
        .w_full()
        .h(px(96.0))
        .items_center()
        .justify_center()
        .rounded(tokens::RADIUS_PILL)
        .bg(rgb(0xff6b00))
        .active(|s| s.scale(0.97))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(rgb(0xff6b00)))
        .on_press(move || {
            snoozed.set(true);
            if let Some(prev) = reset_task.replace(None) {
                prev.cancel();
            }
            let handle = set_timeout(Duration::from_millis(1600), move || {
                snoozed.set(false);
            });
            reset_task.replace(Some(handle));
        })
        .child(
            text(move || {
                if snoozed.get() {
                    SharedString::from("Snoozed")
                } else {
                    SharedString::from("Snooze")
                }
            })
            .text_size(px(20.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(white()),
        )
}

#[component]
fn SlideToConfirmDemo() -> impl IntoElement {
    let controls = view()
        .w_full()
        .max_w(px(288.0))
        .flex_col()
        .gap(px(12.0))
        .child(snooze_button())
        .child(
            glass_slide_to_confirm("Slide to stop")
                .size(GlassSize::Xl)
                .fill(false)
                .mirror(true)
                .square_stop_icon(true)
                .fill_rgb(tokens::hex_rgb(0x171717))
                .success_label("Stopped")
                .reset_after_ms(2600)
                .test_id("demo-slide-confirm"),
        );

    view()
        .w_full()
        .flex_col()
        .items_center()
        .gap(px(24.0))
        .child(alarm_clock_header())
        .child(controls)
}

/// Renders `#04` (`slide-to-confirm`): alarm header, flat orange `Snooze`, and mirroring `Xl` track.
pub fn render_slide_to_confirm_demo() -> AnyElement {
    slide_to_confirm_demo().into_element()
}

fn marquee_row(shift: usize, duration_ms: f32, reverse: bool) -> View {
    let start_x = if reverse { -HALF_TRACK_WIDTH_PT } else { 0.0 };
    let target_x = if reverse { 0.0 } else { -HALF_TRACK_WIDTH_PT };
    let offset_x = animated_value(start_x);

    effect(move || {
        let reduced = reduce_motion();
        offset_x.stop();
        if reduced {
            offset_x.set(-180.0);
            return;
        }
        offset_x.set(start_x);
        let anim = Animation::timing(
            &offset_x,
            target_x,
            Timing::new(duration_ms, Easing::Linear),
        )
        .looped(None);
        drop(anim.start());
    });

    let mut strip = view()
        .flex_row()
        .items_center()
        .flex_shrink_0()
        .gap(px(PILL_GAP_PT))
        .bind_translate_x(&offset_x);

    for color_hex in MARQUEE_COLORS
        .iter()
        .copied()
        .cycle()
        .skip(shift)
        .take(HALF_PILL_COUNT * 2)
    {
        strip = strip.child(
            view()
                .w(px(PILL_WIDTH_PT))
                .h(px(PILL_HEIGHT_PT))
                .flex_shrink_0()
                .rounded(tokens::RADIUS_PILL)
                .bg(rgb(color_hex)),
        );
    }

    view().w_full().flex_row().overflow_hidden().child(strip)
}

fn edge_fade_svg(hex: &str, right_side: bool) -> ImageSrc {
    let (x1, x2) = if right_side {
        ("100%", "0%")
    } else {
        ("0%", "100%")
    };
    let markup = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 44 124\" preserveAspectRatio=\"none\">\
         <defs><linearGradient id=\"g\" x1=\"{x1}\" y1=\"0%\" x2=\"{x2}\" y2=\"0%\">\
           <stop offset=\"0%\" stop-color=\"{hex}\" stop-opacity=\"1\"/>\
           <stop offset=\"100%\" stop-color=\"{hex}\" stop-opacity=\"0\"/>\
         </linearGradient></defs>\
         <rect width=\"44\" height=\"124\" fill=\"url(#g)\"/></svg>"
    );
    svg_data_uri(&markup)
}

fn marquee_edge_fade(right_side: bool) -> View {
    let light_uri = edge_fade_svg("#ececee", right_side);
    let dark_uri = edge_fade_svg("#121315", right_side);

    view()
        .absolute()
        .top_0()
        .bottom_0()
        .when(right_side, |v| v.right_0())
        .when(!right_side, |v| v.left_0())
        .w(px(44.0))
        .justify_center()
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .child(
            svg(move || {
                if dark() {
                    dark_uri.clone()
                } else {
                    light_uri.clone()
                }
            })
            .w(px(44.0))
            .h(px(124.0)),
        )
}

fn weather_card() -> impl IntoElement {
    let top_block = view()
        .flex_col()
        .gap(px(2.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .child(
                    text("Istanbul")
                        .text_size(px(13.0))
                        .line_height(px(16.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(tokens::foreground),
                )
                .child(icon(IconName::MapPin, 11.0).text_color(tokens::foreground)),
        )
        .child(
            text("16°")
                .text_size(px(44.0))
                .line_height(px(46.0))
                .letter_spacing(px(-1.76))
                .font_weight(FontWeight::LIGHT)
                .text_color(tokens::foreground),
        );

    let bottom_block = view()
        .flex_col()
        .gap(px(2.0))
        .child(icon(IconName::Cloud, 16.0).text_color(tokens::foreground))
        .child(
            text("Cloudy")
                .text_size(px(12.0))
                .line_height(px(16.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tokens::foreground),
        )
        .child(
            text("H:19° L:15°")
                .text_size(px(12.0))
                .line_height(px(16.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tokens::muted_foreground),
        );

    glass_card()
        .square(176.0)
        .padding(16.0)
        .justify_between(true)
        .render_scale(0.5)
        .accessibility_label("Istanbul 16° Cloudy")
        .test_id("demo-card-weather")
        .child(top_block)
        .child(bottom_block)
}

#[component]
fn CardDemo() -> impl IntoElement {
    let marquee_backdrop = view()
        .absolute()
        .inset_0()
        .flex_col()
        .justify_center()
        .gap(px(PILL_GAP_PT))
        .overflow_hidden()
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .child(marquee_row(0, 40_000.0, false))
        .child(marquee_row(3, 48_000.0, true))
        .child(marquee_edge_fade(false))
        .child(marquee_edge_fade(true));

    view()
        .relative()
        .w_full()
        .py(px(56.0))
        .items_center()
        .justify_center()
        .overflow_hidden()
        .child(marquee_backdrop)
        .child(weather_card())
}

/// Renders `#05` (`card`): full-bleed dual-row pill marquee behind a frosted Istanbul weather card.
pub fn render_card_demo() -> AnyElement {
    card_demo().into_element()
}
