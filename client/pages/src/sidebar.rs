//! Left 248pt sticky documentation sidebar matching `DocsSidebar` in `src/site/doc-page.tsx`.

use nsh_base::{button, link};
use nsh_core::prelude::*;
use taitide_shared::icons::{IconName, brand_mark, icon};
use taitide_shared::tokens;

use crate::catalog::{
    CATALOG, CatalogBadge, FRAMEWORKS, GET_STARTED_PAGES, LLMS_TXT_URL, VERSION, mono_font,
};

fn section_heading(label: &'static str) -> impl IntoElement {
    tokens::text_caption(text(label))
        .font_weight(FontWeight::MEDIUM)
        .text_color(tokens::muted_foreground)
        .pb_2()
        .pl_3()
}

fn badge_pill(kind: CatalogBadge) -> impl IntoElement {
    let (label, fg): (&'static str, fn() -> AdaptiveColor) = match kind {
        CatalogBadge::New => ("New", tokens::kind_new),
        CatalogBadge::Updated => ("Updated", tokens::kind_improved),
    };
    view()
        .h(px(16.0))
        .px(px(6.0))
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(move || fg().opacity(0.13))
        .child(
            text(label)
                .text_size(px(11.0))
                .line_height(px(11.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg),
        )
}

fn sidebar_row(label: &'static str, active: bool, badge: Option<CatalogBadge>) -> impl IntoElement {
    button()
        .w_full()
        .h(px(32.0))
        .pl_3()
        .pr_2()
        .flex_row()
        .items_center()
        .gap_2()
        .rounded_lg()
        .when(active, |b| b.bg(tokens::muted))
        .when(!active, |b| {
            b.hover(|s| {
                s.bg(move || tokens::muted().opacity(0.6))
                    .text_color(tokens::foreground)
            })
        })
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .child(
            tokens::text_ui(text(label))
                .flex_1()
                .min_w(px(0.0))
                .number_of_lines(1)
                .when(active, |t| t.font_weight(FontWeight::MEDIUM))
                .text_color(move || {
                    if active {
                        tokens::foreground()
                    } else {
                        tokens::muted_foreground()
                    }
                }),
        )
        .child(badge.map(badge_pill))
}

fn framework_section() -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(2.0))
        .child(section_heading("Framework"))
        .children(FRAMEWORKS.iter().map(|fw| {
            let ink = move || {
                if fw.ready {
                    tokens::foreground()
                } else {
                    tokens::faint()
                }
            };
            view()
                .h(px(32.0))
                .pl_3()
                .pr_2()
                .flex_row()
                .items_center()
                .gap_2()
                .text_color(ink)
                .child(brand_mark(fw.mark, 16.0, 16.0))
                .child(
                    tokens::text_ui(text(fw.name))
                        .flex_1()
                        .min_w(px(0.0))
                        .number_of_lines(1)
                        .when(fw.ready, |t| t.font_weight(FontWeight::MEDIUM))
                        .text_color(ink),
                )
                .child((!fw.ready).then(|| {
                    text("Soon")
                        .text_size(px(11.0))
                        .line_height(px(14.0))
                        .text_color(tokens::faint)
                }))
        }))
}

fn get_started_section() -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(2.0))
        .child(section_heading("Get started"))
        .children(
            GET_STARTED_PAGES
                .iter()
                .map(|page| sidebar_row(page.title, page.active, None)),
        )
}

fn components_section() -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(2.0))
        .child(section_heading("Components"))
        .children(
            CATALOG
                .iter()
                .map(|item| sidebar_row(item.title, false, item.badge)),
        )
}

fn resources_section() -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(2.0))
        .child(section_heading("Resources"))
        .child(sidebar_row("Changelog", false, None))
        .child(sidebar_row("Sponsors", false, None))
        .child(
            link()
                .href(LLMS_TXT_URL)
                .w_full()
                .h(px(32.0))
                .pl_3()
                .pr_2()
                .flex_row()
                .items_center()
                .rounded_lg()
                .hover(|s| {
                    s.bg(move || tokens::muted().opacity(0.6))
                        .text_color(tokens::foreground)
                })
                .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
                .child(
                    tokens::text_caption(text("llms.txt"))
                        .font_family(mono_font)
                        .text_color(tokens::muted_foreground),
                ),
        )
}

fn whats_new_card() -> impl IntoElement {
    button()
        .w_full()
        .min_h(px(36.0))
        .py(px(6.0))
        .pl_3()
        .pr_2()
        .flex_row()
        .items_center()
        .gap_2()
        .rounded_xl()
        .border_1()
        .border_color(tokens::border)
        .bg(tokens::surface)
        .hover(|s| s.bg(tokens::muted))
        .active(|s| s.scale(0.98))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .child(
            view()
                .size(px(6.0))
                .rounded_full()
                .flex_shrink_0()
                .bg(tokens::kind_new),
        )
        .child(
            tokens::text_ui(text("What's new"))
                .flex_1()
                .font_weight(FontWeight::MEDIUM)
                .text_color(tokens::foreground),
        )
        .child(
            text(format!("v{VERSION}"))
                .text_size(px(11.0))
                .line_height(px(14.0))
                .font_family(mono_font)
                .tabular_nums()
                .text_color(tokens::muted_foreground),
        )
        .child(
            view()
                .text_color(tokens::muted_foreground)
                .child(icon(IconName::ChevronRight, 14.0)),
        )
}

/// Sticky `248pt` left sidebar with frameworks, nav links, 21 catalog rows, and `What's new` card.
pub fn docs_sidebar() -> impl IntoElement {
    view()
        .sticky()
        .top(px(0.0))
        .w(px(248.0))
        .h(move || px((window().height.0 - 65.0).max(320.0)))
        .flex_shrink_0()
        .flex_col()
        .py_8()
        .px_4()
        .child(
            scroll().flex_1().min_h(px(0.0)).scrollbar(false).child(
                view()
                    .flex_col()
                    .gap(px(28.0))
                    .pb_4()
                    .child(framework_section())
                    .child(get_started_section())
                    .child(components_section())
                    .child(resources_section()),
            ),
        )
        .child(view().pt_4().child(whats_new_card()))
}
