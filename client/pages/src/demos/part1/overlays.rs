//! Live interactive showcase demos `#09` (`select`) and `#10` (`button-group`).

use nsh_core::prelude::*;
use taitide_shared::icons::IconName;
use taitide_shared::tokens;
use taitide_shared::ui::button_group::{
    GlassButtonGroupItem, glass_button_group, glass_button_group_bar,
};
use taitide_shared::ui::glass_layer::{GlassMaterial, GlassSize};
use taitide_shared::ui::menu::{GlassMenu, GlassMenuEntry, GlassMenuItem};
use taitide_shared::ui::select::{SelectOption, glass_select};

use crate::demos::stage_grid::stage_grid;

#[component]
fn SelectDemo() -> impl IntoElement {
    let options = vec![
        SelectOption::new("standard", "Standard"),
        SelectOption::new("express", "Express"),
        SelectOption::new("same-day", "Same day"),
        SelectOption::new("pickup", "Pickup (closed today)").disabled(true),
    ];

    view()
        .relative()
        .w_full()
        .max_w(px(576.0))
        .h(px(300.0))
        .items_center()
        .justify_center()
        .child(stage_grid(13, 7, 40.0, 19.0))
        .child(
            view()
                .flex_col()
                .gap(px(20.0))
                .w(px(256.0))
                .child(
                    tokens::text_body_sm(text("Delivery"))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(tokens::foreground),
                )
                .child(
                    glass_select(options)
                        .accessibility_label("Delivery")
                        .placeholder("Choose a speed")
                        .test_id("demo-select-delivery"),
                ),
        )
}

/// Renders `#09` (`select`): `Delivery` speed picker over a radial grid offset 14pt below center.
pub fn render_select_demo() -> AnyElement {
    select_demo().into_element()
}

fn overflow_actions_menu() -> GlassMenu {
    let entries = vec![
        GlassMenuEntry::Item(GlassMenuItem::new("Mark as read").icon(IconName::Mail)),
        GlassMenuEntry::Item(GlassMenuItem::new("Add label").icon(IconName::Tag)),
        GlassMenuEntry::Item(GlassMenuItem::new("Mute thread").icon(IconName::BellOff)),
        GlassMenuEntry::Separator,
        GlassMenuEntry::Item(
            GlassMenuItem::new("Delete")
                .icon(IconName::Trash)
                .destructive(true),
        ),
    ];

    GlassMenu::icon(IconName::MoreHorizontal, "More", entries)
        .align(Align::End)
        .test_id("demo-bg-more")
}

#[component]
fn ButtonGroupDemo() -> impl IntoElement {
    let back_group = glass_button_group()
        .size(GlassSize::Lg)
        .tint_rgb(tokens::hex_rgb(0x171717))
        .text_color(AdaptiveColor::new(white(), white()))
        .item(
            GlassButtonGroupItem::icon(IconName::ArrowLeft, "Back")
                .reveal("Back")
                .test_id("demo-bg-back"),
        );

    let triage_group = glass_button_group()
        .size(GlassSize::Lg)
        .item(
            GlassButtonGroupItem::icon(IconName::Archive, "Archive")
                .reveal("Archive")
                .test_id("demo-bg-archive"),
        )
        .item(
            GlassButtonGroupItem::icon(IconName::Flag, "Report")
                .reveal("Report")
                .test_id("demo-bg-report"),
        );

    let snooze_group = glass_button_group()
        .size(GlassSize::Lg)
        .material(GlassMaterial::Clear)
        .item(
            GlassButtonGroupItem::icon(IconName::Clock, "Snooze")
                .reveal("Snooze")
                .test_id("demo-bg-snooze"),
        );

    view()
        .relative()
        .w_full()
        .max_w(px(576.0))
        .h(px(288.0))
        .items_center()
        .justify_center()
        .child(stage_grid(13, 7, 40.0, 0.0))
        .child(
            glass_button_group_bar()
                .accessibility_label("Message")
                .test_id("demo-button-group-bar")
                .group(back_group)
                .group(triage_group)
                .group(snooze_group)
                .child(overflow_actions_menu()),
        )
}

/// Renders `#10` (`button-group`): multi-body message toolbar with hover-reveal labels and menu.
pub fn render_button_group_demo() -> AnyElement {
    button_group_demo().into_element()
}
