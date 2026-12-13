//! 21-tile `ComponentGrid` layout matching `src/site/component-grid.tsx`.

use nsh_base::button;
use nsh_core::prelude::*;
use taitide_shared::icons::{IconName, icon};
use taitide_shared::tokens;

use crate::catalog::{CATALOG, ComponentEntry};
use crate::demos::render_tile_demo;

fn tile_stage(entry: &ComponentEntry, wide: bool, is_sm: Memo<bool>) -> impl IntoElement {
    let bleed_x = entry.slug == "card";
    let top_align = entry.slug == "search";
    view()
        .w_full()
        .flex_1()
        .items_center()
        .when(top_align, |v| v.justify_start())
        .when(!top_align, |v| v.justify_center())
        .pt(move || {
            if top_align {
                if is_sm.get() { px(56.0) } else { px(32.0) }
            } else if is_sm.get() {
                px(96.0)
            } else {
                px(64.0)
            }
        })
        .pb(move || if is_sm.get() { px(24.0) } else { px(8.0) })
        .px(move || {
            if bleed_x {
                px(0.0)
            } else if is_sm.get() {
                px(24.0)
            } else {
                px(20.0)
            }
        })
        .min_h(move || {
            if wide {
                if is_sm.get() { px(520.0) } else { px(360.0) }
            } else if is_sm.get() {
                px(420.0)
            } else {
                px(280.0)
            }
        })
        .child(render_tile_demo(entry.slug))
}

fn tile_footer(entry: &ComponentEntry) -> impl IntoElement {
    button()
        .accessibility_label(format!("Open: {}", entry.title))
        .w_full()
        .px(px(28.0))
        .pt(px(16.0))
        .pb(px(24.0))
        .flex_row()
        .items_end()
        .justify_between()
        .gap(px(24.0))
        .hover(|s| s.opacity(0.95))
        .active(|s| s.scale(0.99))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_col()
                .gap_1()
                .child(
                    text(entry.title)
                        .text_size(px(19.0))
                        .line_height(px(24.0))
                        .letter_spacing(px(-0.38))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(tokens::foreground),
                )
                .child(
                    tokens::text_body_sm(text(entry.signature))
                        .max_w(px(320.0))
                        .line_height(px(20.0))
                        .text_color(tokens::muted_foreground),
                ),
        )
        .child(
            view()
                .size(px(36.0))
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(move || tokens::foreground().opacity(0.06))
                .text_color(tokens::foreground)
                .hover(|s| s.bg(move || tokens::foreground().opacity(0.11)))
                .child(icon(IconName::ArrowRight, 16.0)),
        )
}

fn component_tile(
    entry: &'static ComponentEntry,
    wide: bool,
    is_sm: Memo<bool>,
) -> impl IntoElement {
    view()
        .when(!wide, |v| v.flex_1().min_w(px(0.0)))
        .when(wide, |v| v.w_full())
        .flex_col()
        .overflow_hidden()
        .rounded(tokens::RADIUS_TILE)
        .bg(tokens::stage)
        .child(tile_stage(entry, wide, is_sm))
        .child(tile_footer(entry))
}

/// Renders Tile `#00` (`Button`) full-width followed by 10 two-column rows (`#01..#20`).
pub fn component_grid(is_sm: Memo<bool>) -> impl IntoElement {
    let Some((first, rest)) = CATALOG.split_first() else {
        return view().into_element();
    };
    view()
        .w_full()
        .flex_col()
        .gap(px(12.0))
        .child(component_tile(first, true, is_sm))
        .children(rest.chunks(2).map(|pair| {
            view()
                .w_full()
                .style_with(move |s| {
                    if is_sm.get() {
                        s.flex_row()
                    } else {
                        s.flex_col()
                    }
                })
                .gap(px(12.0))
                .children(pair.iter().map(|entry| component_tile(entry, false, is_sm)))
        }))
        .into_element()
}
