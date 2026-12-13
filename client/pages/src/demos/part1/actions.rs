//! Live interactive showcase demos `#00` (`button`), `#01` (`action-button`), and `#02` (`tabs`).

use nsh_base::button;
use nsh_core::prelude::*;
use taitide_shared::icons::{IconName, icon};
use taitide_shared::sweep::WavePalette;
use taitide_shared::tokens;
use taitide_shared::ui::action_button::{GlassActionSweepConfig, glass_action_button};
use taitide_shared::ui::button::{IconPosition, glass_button};
use taitide_shared::ui::counter::GlassCounter;
use taitide_shared::ui::glass_layer::{GlassMaterial, GlassSize};
use taitide_shared::ui::tabs::{GlassTabOption, GlassTabs};

use crate::demos::stage_grid::stage_grid;

const DEPLOY_BLUE_RGB: [f32; 3] = [0.039, 0.424, 1.0];

#[component]
fn ButtonDemo() -> impl IntoElement {
    let playing = signal(false);

    view()
        .relative()
        .w_full()
        .max_w(px(576.0))
        .h(px(288.0))
        .items_center()
        .justify_center()
        .child(stage_grid(13, 7, 40.0, 0.0))
        .child(dynamic(move || {
            let is_playing = playing.get();
            let (label, glyph) = if is_playing {
                ("Pause", IconName::Pause)
            } else {
                ("Play", IconName::Play)
            };
            glass_button(label)
                .size(GlassSize::Xl)
                .material(GlassMaterial::Clear)
                .tint(0.0)
                .icon(glyph)
                .icon_position(IconPosition::Start)
                .test_id("demo-button-play")
                .on_press(move || playing.update(|state| *state = !*state))
        }))
}

/// Renders `#00` (`button`): clear `Xl` glass button over a 13×7 radial hairline grid.
pub fn render_button_demo() -> AnyElement {
    button_demo().into_element()
}

#[component]
fn ActionButtonDemo() -> impl IntoElement {
    let reset_key = signal(0_u64);

    let reset_btn = button()
        .test_id("demo-action-reset")
        .accessibility_label("Start over")
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .px_2()
        .py_1()
        .rounded_md()
        .text_color(tokens::muted_foreground)
        .hover(|s| s.text_color(tokens::foreground))
        .active(|s| s.scale(0.96))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .on_press(move || reset_key.update(|n| *n = n.wrapping_add(1)))
        .child(icon(IconName::RefreshCw, 14.0))
        .child(tokens::text_body_sm(text("Start over")));

    view()
        .flex_col()
        .items_center()
        .gap(px(24.0))
        .child(
            glass_action_button("Deploy to production")
                .size(GlassSize::Lg)
                .material(GlassMaterial::Tinted)
                .tint_rgb(DEPLOY_BLUE_RGB)
                .text_color(AdaptiveColor::new(white(), white()))
                .pending_label("Deploying")
                .success_label("Deployed")
                .duration_ms(1400)
                .reset_key(reset_key)
                .sweep(GlassActionSweepConfig::center(WavePalette::Ocean).same_screen(true))
                .test_id("demo-action-deploy"),
        )
        .child(reset_btn)
}

/// Renders `#01` (`action-button`): blue tinted deploy button with melting droplet and reset action.
pub fn render_action_button_demo() -> AnyElement {
    action_button_demo().into_element()
}

fn distance_for_range(range: &str) -> f64 {
    match range {
        "day" => 8.4,
        "month" => 214.0,
        "year" => 2480.0,
        _ => 52.1,
    }
}

#[component]
fn TabsDemo() -> impl IntoElement {
    let range = signal(SharedString::from("week"));

    let readout = view()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .child(
            GlassCounter::new(move || range.with(|r| distance_for_range(r)))
                .suffix("km")
                .font_size(56.0)
                .suffix_size(24.0)
                .test_id("demo-tabs-counter"),
        )
        .child(
            tokens::text_body_sm(text(move || format!("Distance this {}", range.get())))
                .text_color(tokens::muted_foreground),
        );

    let tabs = GlassTabs::new(
        vec![
            GlassTabOption::new("day", "Day"),
            GlassTabOption::new("week", "Week"),
            GlassTabOption::new("month", "Month"),
            GlassTabOption::new("year", "Year"),
        ],
        range,
    )
    .size(GlassSize::Lg)
    .accessibility_label("Range")
    .test_id("demo-tabs-range");

    view()
        .flex_col()
        .items_center()
        .gap(px(32.0))
        .child(readout)
        .child(tabs)
}

/// Renders `#02` (`tabs`): rolling `GlassCounter` paired with reactive `GlassTabs` range selector.
pub fn render_tabs_demo() -> AnyElement {
    tabs_demo().into_element()
}
