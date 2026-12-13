//! Right 208pt sticky "On this page" rail with animated active bar and Back-to-top control.

use nsh_base::button;
use nsh_core::prelude::*;
use taitide_shared::icons::{IconName, icon};
use taitide_shared::motion::animate_timing;
use taitide_shared::tokens;

use crate::catalog::{TOC_ITEMS, TocEntry};
use crate::sponsors::sponsor_rail;

#[derive(Clone, Copy)]
struct TocState {
    active_id: Signal<&'static str>,
    section_offsets: Stored<[f32; 3]>,
    scroll_ref: ElementRef,
    row_y: Stored<[f32; 3]>,
    row_h: Stored<[f32; 3]>,
    indicator_y: AnimatedValue,
    indicator_h: Signal<f32>,
}

fn toc_item(idx: usize, item: &'static TocEntry, state: TocState) -> impl IntoElement {
    let is_active = move || state.active_id.get() == item.id;
    button()
        .w_full()
        .items_start()
        .py_1()
        .pl_3()
        .hover(|s| s.text_color(tokens::foreground))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .on_layout(move |bounds: &Bounds<Points>| {
            let h = bounds.size.height.0.max(20.0);
            state.row_y.with(|ys| {
                if let Some(slot) = ys.get_mut(idx) {
                    *slot = bounds.origin.y.0;
                }
            });
            state.row_h.with(|hs| {
                if let Some(slot) = hs.get_mut(idx) {
                    *slot = h;
                }
            });
            if state.active_id.get_untracked() == item.id {
                state.indicator_h.set(h);
                state.indicator_y.set(bounds.origin.y.0);
            }
        })
        .on_press(move || {
            state.active_id.set(item.id);
            let offsets = state.section_offsets.get();
            if let Some(&y) = offsets.get(idx) {
                state
                    .scroll_ref
                    .scroll_to_offset(px((y - 24.0).max(0.0)), true);
            }
        })
        .child(tokens::text_ui(text(item.label)).text_color(move || {
            if is_active() {
                tokens::foreground()
            } else {
                tokens::muted_foreground()
            }
        }))
}

fn back_to_top_button(active_id: Signal<&'static str>, scroll_ref: ElementRef) -> impl IntoElement {
    button()
        .accessibility_label("Back to top")
        .mt_5()
        .self_start()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .hover(|s| s.text_color(tokens::foreground))
        .active(|s| s.scale(0.97))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .on_press(move || {
            active_id.set("how-it-works");
            scroll_ref.scroll_to_offset(px(0.0), true);
        })
        .child(
            view()
                .text_color(tokens::faint)
                .child(icon(IconName::ArrowUp, 12.0)),
        )
        .child(tokens::text_caption(text("Back to top")).text_color(tokens::faint))
}

/// Sticky `208pt` right sidebar with `AnimatedValue` active indicator, `Back to top`, and sponsors.
pub fn toc_rail(
    active_id: Signal<&'static str>,
    section_offsets: Stored<[f32; 3]>,
    scroll_ref: ElementRef,
) -> impl IntoElement {
    let state = TocState {
        active_id,
        section_offsets,
        scroll_ref,
        row_y: stored([0.0_f32; 3]),
        row_h: stored([26.0_f32; 3]),
        indicator_y: animated_value(0.0),
        indicator_h: signal(26.0_f32),
    };

    effect(move || {
        let current = state.active_id.get();
        let idx = TOC_ITEMS
            .iter()
            .position(|item| item.id == current)
            .unwrap_or(0);
        let ys = state.row_y.get();
        let hs = state.row_h.get();
        if let (Some(&target_y), Some(&target_h)) = (ys.get(idx), hs.get(idx)) {
            state.indicator_h.set(target_h);
            animate_timing(
                &state.indicator_y,
                target_y,
                200.0,
                Easing::Bezier(0.23, 1.0, 0.32, 1.0),
            );
        }
    });

    view()
        .sticky()
        .top(px(0.0))
        .w(px(208.0))
        .flex_shrink_0()
        .flex_col()
        .py(px(56.0))
        .px_1()
        .child(
            tokens::text_caption(text("On this page"))
                .pb_3()
                .font_weight(FontWeight::MEDIUM)
                .text_color(tokens::faint),
        )
        .child(
            view()
                .relative()
                .flex_col()
                .border_l_1()
                .border_color(tokens::border)
                .child(
                    view()
                        .absolute()
                        .left(px(-1.0))
                        .top(px(0.0))
                        .w(px(1.5))
                        .h(move || px(state.indicator_h.get()))
                        .bg(tokens::foreground)
                        .pointer_events(PointerEvents::None)
                        .accessibility_elements_hidden(true)
                        .bind_translate_y(&state.indicator_y),
                )
                .children(
                    TOC_ITEMS
                        .iter()
                        .enumerate()
                        .map(|(idx, item)| toc_item(idx, item, state)),
                ),
        )
        .child(back_to_top_button(active_id, scroll_ref))
        .child(sponsor_rail())
}
