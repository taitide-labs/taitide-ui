//! Main `max-w-[760px]` article column: header, `Copy page` / `Markdown`, `ComponentGrid`, prose, and pagination.

use std::time::Duration;

use nsh_base::{button, dialog};
use nsh_core::prelude::*;
use taitide_shared::icons::{IconName, icon};
use taitide_shared::motion::animate_timing;
use taitide_shared::tokens;

use crate::catalog::{INTRODUCTION_MARKDOWN, mono_font};
use crate::grid::component_grid;
use crate::sponsors::doc_sponsors;

#[cfg(test)]
mod tests;

fn copy_page_button() -> impl IntoElement {
    let copied = signal(false);
    let reset_task = stored(None::<Spawned<()>>);
    let swap_t = animated_value(0.0);
    let copy_opacity = swap_t.interpolate(&[0.0, 1.0], &[1.0, 0.0]);
    let copy_scale = swap_t.interpolate(&[0.0, 1.0], &[1.0, 0.25]);
    let check_opacity = swap_t.interpolate(&[0.0, 1.0], &[0.0, 1.0]);
    let check_scale = swap_t.interpolate(&[0.0, 1.0], &[0.25, 1.0]);

    button()
        .test_id("copy-page")
        .accessibility_label(move || {
            if copied.get() {
                SharedString::from("Copied")
            } else {
                SharedString::from("Copy page")
            }
        })
        .selected(copied)
        .h(px(28.0))
        .px(px(10.0))
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .rounded_md()
        .border_1()
        .border_color(tokens::border)
        .bg(tokens::background)
        .text_color(tokens::muted_foreground)
        .hover(|s| s.bg(tokens::muted).text_color(tokens::foreground))
        .active(|s| s.scale(0.96))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .on_press(move || {
            drop(set_clipboard_text(INTRODUCTION_MARKDOWN));
            copied.set(true);
            animate_timing(&swap_t, 1.0, 200.0, Easing::Bezier(0.23, 1.0, 0.32, 1.0));
            if let Some(prev) = reset_task.replace(None) {
                prev.cancel();
            }
            let handle = set_timeout(Duration::from_millis(1400), move || {
                copied.set(false);
                animate_timing(&swap_t, 0.0, 200.0, Easing::Bezier(0.23, 1.0, 0.32, 1.0));
            });
            reset_task.replace(Some(handle));
        })
        .child(
            view()
                .relative()
                .size(px(14.0))
                .items_center()
                .justify_center()
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .items_center()
                        .justify_center()
                        .bind_opacity(&copy_opacity)
                        .bind_scale(&copy_scale)
                        .child(icon(IconName::Copy, 14.0)),
                )
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .items_center()
                        .justify_center()
                        .bind_opacity(&check_opacity)
                        .bind_scale(&check_scale)
                        .text_color(tokens::kind_new)
                        .child(icon(IconName::Check, 14.0)),
                ),
        )
        .child(
            tokens::text_caption(text(move || {
                if copied.get() {
                    SharedString::from("Copied")
                } else {
                    SharedString::from("Copy page")
                }
            }))
            .text_color(tokens::muted_foreground),
        )
}

fn markdown_button(markdown_open: Signal<bool>) -> impl IntoElement {
    button()
        .test_id("markdown-button")
        .accessibility_label("Markdown")
        .h(px(28.0))
        .px(px(10.0))
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .rounded_md()
        .border_1()
        .border_color(tokens::border)
        .bg(tokens::background)
        .text_color(tokens::muted_foreground)
        .hover(|s| s.bg(tokens::muted).text_color(tokens::foreground))
        .active(|s| s.scale(0.96))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .on_press(move || markdown_open.set(true))
        .child(icon(IconName::FileText, 14.0))
        .child(tokens::text_caption(text("Markdown")).text_color(tokens::muted_foreground))
}

fn article_header(markdown_open: Signal<bool>) -> impl IntoElement {
    view()
        .flex_col()
        .gap_3()
        .pb_3()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_4()
                .child(
                    tokens::text_caption(text("Get started"))
                        .font_family(mono_font)
                        .text_color(tokens::faint),
                )
                .child(
                    button()
                        .accessibility_label("Next: Installation")
                        .size(px(28.0))
                        .items_center()
                        .justify_center()
                        .rounded_md()
                        .border_1()
                        .border_color(tokens::border)
                        .bg(tokens::background)
                        .text_color(tokens::muted_foreground)
                        .hover(|s| s.bg(tokens::muted).text_color(tokens::foreground))
                        .active(|s| s.scale(0.95))
                        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
                        .child(icon(IconName::ArrowRight, 14.0)),
                ),
        )
        .child(
            text("Introduction")
                .text_size(px(40.0))
                .line_height(px(42.0))
                .letter_spacing(px(-0.4))
                .font_weight(FontWeight::BOLD)
                .text_color(tokens::foreground),
        )
        .child(
            tokens::text_lead(text(
                "Glass components for React. Copy a file, get exactly what the demo shows.",
            ))
            .max_w(px(680.0))
            .text_color(tokens::muted_foreground),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap_2()
                .pt_1()
                .child(copy_page_button())
                .child(markdown_button(markdown_open)),
        )
}

fn section_heading(
    title: &'static str,
    idx: usize,
    prose_base_y: Stored<f32>,
    heading_rel_y: Stored<[f32; 3]>,
    section_offsets: Stored<[f32; 3]>,
) -> impl IntoElement {
    view()
        .pt(px(40.0))
        .on_layout(move |bounds: &Bounds<Points>| {
            heading_rel_y.with(|rel| {
                if let Some(slot) = rel.get_mut(idx) {
                    *slot = bounds.origin.y.0;
                }
            });
            let base = prose_base_y.get();
            section_offsets.with(|offsets| {
                if let Some(slot) = offsets.get_mut(idx) {
                    *slot = base + bounds.origin.y.0;
                }
            });
        })
        .child(
            tokens::text_title(text(title))
                .text_size(px(22.0))
                .line_height(px(27.5))
                .letter_spacing(px(-0.44))
                .text_color(tokens::foreground),
        )
}

fn bullet_row(lead: &'static str, body: &'static str) -> impl IntoElement {
    view()
        .flex_row()
        .items_start()
        .gap_3()
        .pl_1()
        .child(
            view()
                .mt(px(10.0))
                .size(px(5.0))
                .flex_shrink_0()
                .rounded_full()
                .bg(tokens::border_strong),
        )
        .child(
            tokens::text_body(text(""))
                .flex_1()
                .min_w(px(0.0))
                .line_height(px(25.5))
                .text_color(tokens::muted_foreground)
                .child(
                    text(lead)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(tokens::foreground),
                )
                .child(text(" "))
                .child(text(body)),
        )
}

fn prose_sections(section_offsets: Stored<[f32; 3]>) -> impl IntoElement {
    let prose_base_y = stored(0.0_f32);
    let heading_rel_y = stored([0.0_f32; 3]);
    view()
        .flex_col()
        .gap(px(20.0))
        .on_layout(move |bounds: &Bounds<Points>| {
            let base = bounds.origin.y.0;
            prose_base_y.replace(base);
            let rel = heading_rel_y.get();
            section_offsets.with(|offsets| {
                for (slot, rel_y) in offsets.iter_mut().zip(rel.iter().copied()) {
                    *slot = base + rel_y;
                }
            });
        })
        .child(section_heading(
            "How it works",
            0,
            prose_base_y,
            heading_rel_y,
            section_offsets,
        ))
        .child(
            view()
                .flex_col()
                .gap_2()
                .child(bullet_row(
                    "One engine.",
                    "One WebGL2 context draws every glass surface on the page, in plain TypeScript files with no graphics library; only Slider, Switch and Checkbox keep a renderer of their own, a second context in the same plain WebGL2. Where a component needs behaviour (keyboard, focus, forms, ARIA), it comes from UI SDK.",
                ))
                .child(bullet_row(
                    "Your DOM.",
                    "The glass is a canvas behind your own elements, so any router, any styling and your own markup keep working.",
                ))
                .child(bullet_row(
                    "Free at rest.",
                    "The render loop runs only while a spring moves and stops completely when nothing does.",
                )),
        )
        .child(section_heading(
            "Browser support",
            1,
            prose_base_y,
            heading_rel_y,
            section_offsets,
        ))
        .child(
            tokens::text_body(text(
                "The glass needs WebGL2, which current desktop and mobile browsers have. Without it, or before the first frame, every component keeps its plain CSS look: never a blank box. With reduced motion the springs stand still and the badge text stops.",
            ))
            .line_height(px(25.5))
            .text_color(tokens::muted_foreground),
        )
        .child(section_heading(
            "The one rule",
            2,
            prose_base_y,
            heading_rel_y,
            section_offsets,
        ))
        .child(
            tokens::text_body(text(
                "Copy the files verbatim. The look lives in the exact shader constants and spring values. Customise through props and classes, never by editing the engine.",
            ))
            .line_height(px(25.5))
            .text_color(tokens::muted_foreground),
        )
}

fn pagination_footer() -> impl IntoElement {
    view()
        .mt_7()
        .flex_row()
        .gap_3()
        .child(view().flex_1().min_w(px(0.0)))
        .child(
            button()
                .accessibility_label("Next: Installation")
                .flex_1()
                .min_w(px(0.0))
                .p_4()
                .flex_col()
                .items_end()
                .gap_1()
                .rounded_xl()
                .border_1()
                .border_color(tokens::border)
                .hover(|s| s.bg(tokens::muted))
                .active(|s| s.scale(0.99))
                .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .text_color(tokens::muted_foreground)
                        .child(tokens::text_ui(text("Next")).text_color(tokens::muted_foreground))
                        .child(icon(IconName::ArrowRight, 14.0)),
                )
                .child(
                    tokens::text_ui(text("Installation"))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(tokens::foreground),
                ),
        )
}

/// Renders the Markdown preview modal when `markdown_open` is active.
pub fn markdown_preview_dialog(markdown_open: Signal<bool>) -> impl IntoElement {
    let close = move || markdown_open.set(false);
    when(markdown_open, move || {
        dialog()
            .presentation(ModalPresentation::FormSheet)
            .on_cancel(close)
            .flex_1()
            .items_center()
            .justify_center()
            .p_4()
            .bg(move || tokens::foreground().opacity(0.35))
            .child(
                view()
                    .w(move || px((window().width.0 - 32.0).clamp(300.0, 680.0)))
                    .h(move || px((window().height.0 * 0.72).clamp(320.0, 580.0)))
                    .max_h(move || px((window().height.0 - 64.0).max(240.0)))
                    .flex_col()
                    .overflow_hidden()
                    .rounded_2xl()
                    .border_1()
                    .border_color(tokens::border)
                    .bg(tokens::popover)
                    .shadow_xl()
                    .child(
                        view()
                            .h(px(48.0))
                            .flex_shrink_0()
                            .px_4()
                            .border_b_1()
                            .border_color(tokens::border)
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                tokens::text_ui(text("introduction.md"))
                                    .font_family(mono_font)
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(tokens::foreground),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        button()
                                            .accessibility_label("Copy Markdown")
                                            .h(px(28.0))
                                            .px(px(10.0))
                                            .items_center()
                                            .justify_center()
                                            .rounded_md()
                                            .border_1()
                                            .border_color(tokens::border)
                                            .hover(|s| s.bg(tokens::muted))
                                            .on_press(move || {
                                                drop(set_clipboard_text(INTRODUCTION_MARKDOWN));
                                            })
                                            .child(
                                                tokens::text_caption(text("Copy"))
                                                    .text_color(tokens::foreground),
                                            ),
                                    )
                                    .child(
                                        button()
                                            .accessibility_label("Close Markdown preview")
                                            .size(px(28.0))
                                            .items_center()
                                            .justify_center()
                                            .rounded_md()
                                            .hover(|s| s.bg(tokens::muted))
                                            .on_press(close)
                                            .child(icon(IconName::X, 14.0)),
                                    ),
                            ),
                    )
                    .child(
                        scroll().flex_1().min_h(px(0.0)).child(
                            view().test_id("markdown-dialog-body").p_4().child(
                                tokens::text_caption(text(INTRODUCTION_MARKDOWN))
                                    .font_family(mono_font)
                                    .line_height(px(20.0))
                                    .text_color(tokens::muted_foreground),
                            ),
                        ),
                    ),
            )
    })
}

/// Main `max-w-[760px]` documentation article for `/docs` Introduction.
pub fn doc_article(
    section_offsets: Stored<[f32; 3]>,
    markdown_open: Signal<bool>,
    is_sm: Memo<bool>,
    is_xl: Memo<bool>,
) -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(0.0))
        .items_center()
        .child(
            view()
                .w_full()
                .max_w(px(760.0))
                .min_w(px(0.0))
                .py(move || if is_sm.get() { px(56.0) } else { px(40.0) })
                .flex_col()
                .gap(px(20.0))
                .child(article_header(markdown_open))
                .child(
                    tokens::text_body(text(
                        "Liquid Glass UI is a set of React components drawn in WebGL2. Each does one thing the others don't. There is no npm package: you copy the files into your project, and they are yours.",
                    ))
                    .line_height(px(25.5))
                    .text_color(tokens::muted_foreground),
                )
                .child(component_grid(is_sm))
                .child(prose_sections(section_offsets))
                .child(doc_sponsors(is_xl))
                .child(pagination_footer()),
        )
}
