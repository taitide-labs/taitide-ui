//! Outer 1320px rail column, `.rivet` corner nodes, responsive 3-column shell, and root page.

use nsh_core::prelude::*;
use taitide_shared::tokens;
use taitide_shared::ui::dialog::{GlassDialogHost, glass_dialog_outlet};
use taitide_shared::ui::toast::{ToastStore, glass_toaster};

use crate::article::{doc_article, markdown_preview_dialog};
use crate::footer::site_footer;
use crate::header::site_header;
use crate::sidebar::docs_sidebar;
use crate::toc::toc_rail;

/// Corner positions for [`rivets`] at rail and divider intersections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RivetCorner {
    /// Top-left rail intersection.
    TopLeft,
    /// Top-right rail intersection.
    TopRight,
    /// Bottom-left rail intersection.
    BottomLeft,
    /// Bottom-right rail intersection.
    BottomRight,
}

fn single_rivet(corner: RivetCorner) -> impl IntoElement {
    let base = view()
        .absolute()
        .z_index(2)
        .size(px(7.0))
        .rounded(px(2.0))
        .bg(tokens::background)
        .border_1()
        .border_color(tokens::node)
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true);

    match corner {
        RivetCorner::TopLeft => base.top(px(-3.5)).left(px(-3.5)),
        RivetCorner::TopRight => base.top(px(-3.5)).right(px(-3.5)),
        RivetCorner::BottomLeft => base.bottom(px(-3.5)).left(px(-3.5)),
        RivetCorner::BottomRight => base.bottom(px(-3.5)).right(px(-3.5)),
    }
}

/// Renders `7×7pt` square `.rivet` corner nodes over rail intersections.
pub fn rivets(corners: &[RivetCorner]) -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .children(corners.iter().copied().map(single_rivet))
}

fn active_section_for_scroll(scroll_y: f32, offsets: [f32; 3]) -> &'static str {
    let probe = scroll_y + 120.0;
    if let Some(&third) = offsets.get(2)
        && third > 0.0
        && probe >= third
    {
        return "the-one-rule";
    }
    if let Some(&second) = offsets.get(1)
        && second > 0.0
        && probe >= second
    {
        return "browser-support";
    }
    "how-it-works"
}

/// Complete 1:1 `/docs` (Introduction) chrome, sidebar, 21-tile grid, TOC, and footer.
#[component]
pub fn DocsIntroductionPage() -> impl IntoElement {
    let scroll_ref = element_ref();
    let active_toc = signal("how-it-works");
    let section_offsets = stored([0.0_f32; 3]);
    let markdown_open = signal(false);
    let toast_store = ToastStore::new();
    let dialog_host = GlassDialogHost::new();
    provide_context(toast_store);
    provide_context(dialog_host);
    effect(move || {
        toast_store.set_viewport_width(window().width.0);
    });

    let is_sm = computed(|| window().width.0 >= 640.0);
    let is_md = computed(|| window().width.0 >= 768.0);
    let is_lg = computed(|| window().width.0 >= 1024.0);
    let is_xl = computed(|| window().width.0 >= 1280.0);

    view()
        .flex_1()
        .bg(tokens::background)
        .text_color(tokens::foreground)
        .child(site_header(is_sm, is_md, is_lg))
        .child(
            scroll()
                .element_ref(&scroll_ref)
                .flex_1()
                .min_h(px(0.0))
                .on_scroll(move |ev: &ScrollEvent| {
                    let next = active_section_for_scroll(ev.offset.y.0, section_offsets.get());
                    if active_toc.get_untracked() != next {
                        active_toc.set(next);
                    }
                })
                .child(
                    view()
                        .w_full()
                        .flex_col()
                        .items_center()
                        .child(
                            view()
                                .w_full()
                                .px(move || if is_sm.get() { px(24.0) } else { px(16.0) })
                                .items_center()
                                .child(
                                    view()
                                        .w_full()
                                        .max_w(px(1320.0))
                                        .min_h(move || px((window().height.0 - 65.0).max(320.0)))
                                        .border_l_1()
                                        .border_r_1()
                                        .border_color(tokens::rail)
                                        .pl(move || {
                                            if is_lg.get() {
                                                px(0.0)
                                            } else if is_sm.get() {
                                                px(24.0)
                                            } else {
                                                px(16.0)
                                            }
                                        })
                                        .pr(move || if is_sm.get() { px(24.0) } else { px(16.0) })
                                        .flex_row()
                                        .items_start()
                                        .gap(move || {
                                            if is_xl.get() {
                                                px(56.0)
                                            } else if is_lg.get() {
                                                px(40.0)
                                            } else {
                                                px(0.0)
                                            }
                                        })
                                        .child(when(is_lg, docs_sidebar))
                                        .child(
                                            view()
                                                .flex_1()
                                                .min_w(px(0.0))
                                                .flex_row()
                                                .items_start()
                                                .gap(
                                                    move || {
                                                        if is_xl.get() { px(48.0) } else { px(0.0) }
                                                    },
                                                )
                                                .child(doc_article(
                                                    section_offsets,
                                                    markdown_open,
                                                    is_sm,
                                                    is_xl,
                                                ))
                                                .child(when(is_xl, move || {
                                                    toc_rail(
                                                        active_toc,
                                                        section_offsets,
                                                        scroll_ref,
                                                    )
                                                })),
                                        ),
                                ),
                        )
                        .child(site_footer(is_sm, is_lg)),
                ),
        )
        .child(markdown_preview_dialog(markdown_open))
        .child(glass_dialog_outlet(dialog_host))
        .child(glass_toaster(toast_store))
}
