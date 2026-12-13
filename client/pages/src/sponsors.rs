//! Sponsors rail cards and inline sponsor note matching `src/site/sponsors.tsx`.

use nsh_base::link;
use nsh_core::prelude::*;
use taitide_shared::icons::{BrandMark, IconName, brand_mark, icon};
use taitide_shared::tokens;

use crate::catalog::{
    BACKER_AVATAR_URL, BACKER_GITHUB_URL, SPONSOR_URL, THRIVE_ON_DEV_URL, mono_font,
};

fn card_header(title: &'static str) -> impl IntoElement {
    link()
        .href(SPONSOR_URL)
        .w_full()
        .h(px(32.0))
        .pl_3()
        .pr(px(10.0))
        .flex_row()
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(tokens::border)
        .hover(|s| {
            s.bg(move || tokens::muted().opacity(0.6))
                .text_color(tokens::foreground)
        })
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .child(
            tokens::text_caption(text(title))
                .font_weight(FontWeight::MEDIUM)
                .text_color(tokens::muted_foreground),
        )
        .child(
            view()
                .text_color(tokens::faint)
                .child(icon(IconName::ArrowRight, 14.0)),
        )
}

fn thrive_on_dev_cell() -> impl IntoElement {
    link()
        .href(THRIVE_ON_DEV_URL)
        .accessibility_label("ThriveOnDev")
        .w_full()
        .h(px(56.0))
        .px_3()
        .items_center()
        .justify_center()
        .text_color(tokens::foreground)
        .hover(|s| s.bg(move || tokens::muted().opacity(0.6)))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .child(brand_mark(BrandMark::ThriveOnDev, 150.0, 45.0))
}

fn backer_cell(avatar_size: f32) -> impl IntoElement {
    let avatar_failed = signal(false);
    view().p_2().items_center().justify_center().child(
        link()
            .href(BACKER_GITHUB_URL)
            .accessibility_label("@f")
            .h(px(36.0))
            .px_2()
            .flex_row()
            .items_center()
            .gap_2()
            .rounded_md()
            .hover(|s| {
                s.bg(move || tokens::muted().opacity(0.6))
                    .text_color(tokens::foreground)
            })
            .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
            .child(
                view()
                    .size(px(avatar_size))
                    .rounded_full()
                    .overflow_hidden()
                    .bg(tokens::muted)
                    .border_1()
                    .border_color(tokens::border)
                    .items_center()
                    .justify_center()
                    .child(when(
                        move || !avatar_failed.get(),
                        move || {
                            image(BACKER_AVATAR_URL)
                                .size(px(avatar_size))
                                .object_fit(ResizeMode::Cover)
                                .rounded_full()
                                .on_error(move |_: &str| avatar_failed.set(true))
                        },
                    ))
                    .child(when(avatar_failed, move || {
                        text("f")
                            .text_size(px(11.0))
                            .font_family(mono_font)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(tokens::muted_foreground)
                    })),
            )
            .child(
                tokens::text_caption(text("@f"))
                    .font_family(mono_font)
                    .text_color(tokens::muted_foreground),
            ),
    )
}

/// Right-rail `Sponsors` (`ThriveOnDev`) and `Individual sponsors` (`@f`) cards.
pub fn sponsor_rail() -> impl IntoElement {
    view()
        .w_full()
        .flex_col()
        .child(
            view()
                .mt_8()
                .overflow_hidden()
                .rounded_xl()
                .border_1()
                .border_color(tokens::border)
                .child(card_header("Sponsors"))
                .child(thrive_on_dev_cell()),
        )
        .child(
            view()
                .mt_3()
                .overflow_hidden()
                .rounded_xl()
                .border_1()
                .border_color(tokens::border)
                .child(card_header("Individual sponsors"))
                .child(backer_cell(24.0)),
        )
}

/// End-of-article sponsors note, plus compact cards when the right rail is hidden (`< 1280px`).
pub fn doc_sponsors(is_xl: Memo<bool>) -> impl IntoElement {
    view()
        .mt_10()
        .flex_col()
        .gap_5()
        .child(when(
            move || !is_xl.get(),
            || {
                view()
                    .flex_col()
                    .gap_5()
                    .child(
                        view()
                            .overflow_hidden()
                            .rounded_xl()
                            .border_1()
                            .border_color(tokens::border)
                            .child(card_header("Sponsors"))
                            .child(thrive_on_dev_cell()),
                    )
                    .child(
                        view()
                            .overflow_hidden()
                            .rounded_xl()
                            .border_1()
                            .border_color(tokens::border)
                            .child(card_header("Individual sponsors"))
                            .child(backer_cell(24.0)),
                    )
            },
        ))
        .child(
            view()
                .border_l(px(2.0))
                .border_color(tokens::border_strong)
                .pl_4()
                .child(
                    tokens::text_ui(text(""))
                        .line_height(px(22.0))
                        .text_color(tokens::muted_foreground)
                        .child(text(
                            "Liquid Glass is built and maintained by one person. If it saves you time, you can ",
                        ))
                        .child(
                            link()
                                .href(SPONSOR_URL)
                                .underline()
                                .hover(|s| s.opacity(0.8))
                                .child(
                                    tokens::text_ui(text("sponsor the work"))
                                        .text_color(tokens::foreground),
                                ),
                        )
                        .child(text(".")),
                ),
        )
}
