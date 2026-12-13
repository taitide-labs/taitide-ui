//! Full-bleed site footer matching `SiteFooter` in `src/site/chrome.tsx`.

use nsh_base::link;
use nsh_core::prelude::*;
use taitide_shared::icons::{BrandMark, brand_mark};
use taitide_shared::tokens;

use crate::catalog::{
    AUTHOR_GITHUB_URL, CATALOG, GET_STARTED_PAGES, LLMS_TXT_URL, ONEMORETHINK_URL, REPO_URL,
    VERSION, mono_font,
};
use crate::shell::{RivetCorner, rivets};

fn footer_link(label: &'static str, href: &'static str) -> impl IntoElement {
    link()
        .href(href)
        .self_start()
        .rounded_sm()
        .hover(|s| s.text_color(tokens::foreground))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .child(tokens::text_ui(text(label)).text_color(tokens::muted_foreground))
}

fn column_heading(label: &'static str) -> impl IntoElement {
    tokens::text_caption(text(label))
        .font_weight(FontWeight::MEDIUM)
        .text_color(tokens::foreground)
        .pb_3()
}

fn brand_column(is_lg: Memo<bool>) -> impl IntoElement {
    let logo_width = 56.0 * (483.0 / 347.0);
    view()
        .when(is_lg.get(), |v| v.w(px(280.0)).flex_shrink_0())
        .flex_col()
        .items_start()
        .gap_4()
        .child(
            link()
                .href(ONEMORETHINK_URL)
                .accessibility_label("OneMoreThink")
                .text_color(tokens::foreground)
                .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
                .child(brand_mark(BrandMark::Logo, logo_width, 56.0)),
        )
        .child(
            tokens::text_ui(text("React components drawn in WebGL2."))
                .max_w(px(240.0))
                .line_height(px(21.0))
                .text_color(tokens::muted_foreground),
        )
        .child(
            view()
                .h(px(28.0))
                .flex_row()
                .items_center()
                .gap_2()
                .rounded_full()
                .border_1()
                .border_color(tokens::border)
                .pl(px(10.0))
                .pr(px(12.0))
                .child(view().size(px(6.0)).rounded_full().bg(tokens::kind_new))
                .child(
                    tokens::text_caption(text(format!("v{VERSION}")))
                        .font_family(mono_font)
                        .text_color(tokens::muted_foreground),
                )
                .child(tokens::text_caption(text("·")).text_color(tokens::faint))
                .child(
                    tokens::text_caption(text("What's new"))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(tokens::muted_foreground),
                ),
        )
}

fn docs_column() -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(140.0))
        .flex_col()
        .gap_2()
        .child(column_heading("Docs"))
        .children(GET_STARTED_PAGES.iter().map(|p| footer_link(p.title, "#")))
}

fn components_column() -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(150.0))
        .flex_col()
        .gap_2()
        .child(column_heading("Components"))
        .children(CATALOG.iter().map(|c| footer_link(c.title, "#")))
}

fn resources_column() -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(140.0))
        .flex_col()
        .gap_2()
        .child(column_heading("Resources"))
        .child(footer_link("Changelog", "#"))
        .child(footer_link("Sponsors", "#"))
        .child(footer_link("llms.txt", LLMS_TXT_URL))
        .child(footer_link("GitHub", REPO_URL))
}

fn language_pill() -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .rounded_full()
        .border_1()
        .border_color(tokens::border)
        .p(px(2.0))
        .child(
            view()
                .h(px(24.0))
                .px(px(10.0))
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(tokens::muted)
                .child(tokens::text_caption(text("English")).text_color(tokens::foreground)),
        )
        .child(
            view()
                .h(px(24.0))
                .px(px(10.0))
                .items_center()
                .justify_center()
                .rounded_full()
                .child(tokens::text_caption(text("Türkçe")).text_color(tokens::muted_foreground)),
        )
}

fn sub_footer(is_sm: Memo<bool>) -> impl IntoElement {
    view()
        .w_full()
        .border_t_1()
        .border_color(tokens::rail)
        .items_center()
        .child(
            view()
                .w_full()
                .px(move || if is_sm.get() { px(24.0) } else { px(16.0) })
                .items_center()
                .child(
                    view()
                        .relative()
                        .w_full()
                        .max_w(px(1320.0))
                        .border_l_1()
                        .border_r_1()
                        .border_color(tokens::rail)
                        .px(move || if is_sm.get() { px(40.0) } else { px(24.0) })
                        .py(px(20.0))
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .child(rivets(&[RivetCorner::TopLeft, RivetCorner::TopRight]))
                        .child(
                            tokens::text_caption(text(""))
                                .text_color(tokens::faint)
                                .child(text("MIT licensed. Started by "))
                                .child(
                                    link()
                                        .href(AUTHOR_GITHUB_URL)
                                        .hover(|s| s.text_color(tokens::foreground))
                                        .child(
                                            tokens::text_caption(text("bilalgursen"))
                                                .text_color(tokens::muted_foreground),
                                        ),
                                )
                                .child(text(" from Türkiye 🇹🇷")),
                        )
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap(px(20.0))
                                .child(
                                    tokens::text_caption(text("React · WebGL2 · UI SDK"))
                                        .font_family(mono_font)
                                        .text_color(tokens::faint),
                                )
                                .child(language_pill()),
                        ),
                ),
        )
}

/// Full-width footer with 4-column desktop directory and bottom copyright/language bar.
pub fn site_footer(is_sm: Memo<bool>, is_lg: Memo<bool>) -> impl IntoElement {
    view()
        .w_full()
        .border_t_1()
        .border_color(tokens::rail)
        .items_center()
        .child(
            view()
                .w_full()
                .px(move || if is_sm.get() { px(24.0) } else { px(16.0) })
                .items_center()
                .child(
                    view()
                        .relative()
                        .w_full()
                        .max_w(px(1320.0))
                        .border_l_1()
                        .border_r_1()
                        .border_color(tokens::rail)
                        .px(move || if is_sm.get() { px(40.0) } else { px(24.0) })
                        .pt(px(56.0))
                        .pb(px(40.0))
                        .child(rivets(&[RivetCorner::TopLeft, RivetCorner::TopRight]))
                        .child(dynamic(move || {
                            let desktop_row = is_lg.get();
                            if desktop_row {
                                view()
                                    .flex_row()
                                    .items_start()
                                    .gap(px(40.0))
                                    .child(brand_column(is_lg))
                                    .child(docs_column())
                                    .child(components_column())
                                    .child(resources_column())
                                    .into_element()
                            } else {
                                view()
                                    .flex_col()
                                    .gap(px(40.0))
                                    .child(brand_column(is_lg))
                                    .child(
                                        view()
                                            .flex_row()
                                            .flex_wrap()
                                            .gap(px(40.0))
                                            .child(docs_column())
                                            .child(resources_column()),
                                    )
                                    .child(components_column())
                                    .into_element()
                            }
                        })),
                ),
        )
        .child(sub_footer(is_sm))
}
