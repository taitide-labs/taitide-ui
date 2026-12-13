//! Sticky top header, floating dock with sliding highlight, `DocsPanel` popover, and theme sweep trigger.

use nsh_base::{OpenChangeReason, PopoverEvent, button, dialog, link, popover};
use nsh_core::{AccessibilityValue, LayoutCurve, LayoutTransition, prelude::*};
use taitide_shared::icons::{BrandMark, IconName, brand_mark, icon};
use taitide_shared::motion::animate_timing;
use taitide_shared::sweep::use_sweep;
use taitide_shared::tokens;

use crate::catalog::{
    CATALOG, FRAMEWORKS, GET_STARTED_PAGES, GITHUB_STARS, LLMS_TXT_URL, REPO_URL, VERSION,
    VERSION_TAG, mono_font,
};
use crate::shell::{RivetCorner, rivets};

#[derive(Clone, Copy)]
struct DockState {
    docs_open: Signal<bool>,
    pointer_in: Signal<bool>,
    focus_in: Signal<bool>,
    instant: Signal<bool>,
    active_ref: Signal<Option<ElementRef>>,
    hl_opacity: AnimatedValue,
    chevron_rot: AnimatedValue,
}

impl DockState {
    fn new() -> Self {
        Self {
            docs_open: signal(false),
            pointer_in: signal(false),
            focus_in: signal(false),
            instant: signal(true),
            active_ref: signal(None),
            hl_opacity: animated_value(0.0),
            chevron_rot: animated_value(0.0),
        }
    }

    fn is_shown(&self) -> bool {
        self.active_ref.get_untracked().is_some()
            && (self.pointer_in.get_untracked()
                || self.focus_in.get_untracked()
                || self.docs_open.get_untracked())
    }

    fn sync_opacity(&self) {
        let target = if self.is_shown() { 1.0 } else { 0.0 };
        animate_timing(&self.hl_opacity, target, 150.0, Easing::EaseOut);
    }

    fn move_to(&self, target: ElementRef) {
        let was_shown = self.is_shown();
        self.instant.set(!was_shown);
        self.active_ref.set(Some(target));
        self.sync_opacity();
        if !was_shown {
            let instant = self.instant;
            drop(request_animation_frame(move |_| {
                instant.set(false);
            }));
        }
    }

    fn set_docs_open(&self, open: bool, docs_ref: ElementRef) {
        self.docs_open.set(open);
        animate_timing(
            &self.chevron_rot,
            if open { 180.0 } else { 0.0 },
            200.0,
            Easing::Bezier(0.23, 1.0, 0.32, 1.0),
        );
        if open {
            self.move_to(docs_ref);
        } else {
            self.sync_opacity();
        }
    }
}

fn brand_block() -> impl IntoElement {
    let mark_w = 40.0 * (505.0 / 350.0);
    view()
        .relative()
        .min_w(px(90.0))
        .h(px(40.0))
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .child(
            link()
                .href("#")
                .accessibility_label("Liquid Glass UI")
                .flex_row()
                .items_center()
                .text_color(tokens::foreground)
                .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
                .child(brand_mark(BrandMark::Wordmark, mark_w, 40.0)),
        )
        .child(
            link()
                .href("#")
                .accessibility_label(format!("Changelog: {VERSION_TAG}"))
                .absolute()
                .bottom(px(0.0))
                .left(px(30.0))
                .hover(|s| s.text_color(tokens::foreground))
                .child(
                    tokens::text_micro(text(VERSION_TAG))
                        .whitespace_nowrap()
                        .text_color(tokens::faint),
                ),
        )
}

fn panel_row(
    title: &'static str,
    description: &'static str,
    on_close: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .on_press(on_close)
        .w_full()
        .flex_col()
        .items_start()
        .gap_1()
        .rounded_lg()
        .px_3()
        .py(px(10.0))
        .hover(|s| s.bg(tokens::muted))
        .active(|s| s.bg(tokens::muted).scale(0.99))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .child(
            tokens::text_ui(text(title))
                .line_height(px(14.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(tokens::foreground),
        )
        .child(
            tokens::text_ui(text(description))
                .line_height(px(18.0))
                .text_color(tokens::muted_foreground),
        )
}

fn docs_panel(state: DockState, docs_ref: ElementRef) -> impl IntoElement {
    let close = move || state.set_docs_open(false, docs_ref);
    view()
        .w(move || px((window().width.0 - 32.0).clamp(260.0, 520.0)))
        .flex_col()
        .gap_1()
        .p_2()
        .child(
            view()
                .flex_col()
                .gap(px(2.0))
                .children(
                    GET_STARTED_PAGES
                        .iter()
                        .map(|page| panel_row(page.title, page.description, close)),
                )
                .child(panel_row(
                    "Changelog",
                    "Every version of Liquid Glass UI and the patch releases under it: what is new, what got better, what was fixed.",
                    close,
                ))
                .child(panel_row(
                    "Sponsors",
                    "The companies and people who pay for the work, and where their logos appear.",
                    close,
                )),
        )
        .child(
            view()
                .border_t_1()
                .border_color(tokens::border)
                .pt_1()
                .child(
                    link()
                        .href(LLMS_TXT_URL)
                        .on_press(close)
                        .w_full()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .rounded_lg()
                        .px_3()
                        .py(px(10.0))
                        .hover(|s| s.bg(tokens::muted))
                        .focus_visible(|s| {
                            s.outline(px(2.0)).outline_color(tokens::ring)
                        })
                        .child(
                            tokens::text_caption(text("llms.txt"))
                                .font_family(mono_font)
                                .text_color(tokens::foreground),
                        )
                        .child(
                            tokens::text_ui(text("Plain text for language models"))
                                .text_color(tokens::muted_foreground),
                        ),
                ),
        )
}

fn dock_item_style(item_ref: ElementRef, state: DockState, active: bool) -> View {
    view()
        .element_ref(&item_ref)
        .h(px(32.0))
        .px(px(14.0))
        .flex_row()
        .items_center()
        .gap_1()
        .rounded_full()
        .on_mouse_enter(move |_: &MouseEvent| state.move_to(item_ref))
        .on_focus(move || {
            state.focus_in.set(true);
            state.move_to(item_ref);
        })
        .on_blur(move || {
            state.focus_in.set(false);
            state.sync_opacity();
        })
        .hover(|s| s.text_color(tokens::foreground))
        .active(|s| s.scale(0.96))
        .style_when(move || active, |s| s.text_color(tokens::foreground))
}

fn dock_link(label: &'static str, active: bool, state: DockState) -> impl IntoElement {
    let item_ref = element_ref();
    let label_color = move || {
        if active {
            tokens::foreground()
        } else {
            tokens::muted_foreground()
        }
    };
    dock_item_style(item_ref, state, active)
        .role(AccessibilityRole::Link)
        .label(label)
        .focusable(true)
        .child(
            tokens::text_ui(text(label))
                .whitespace_nowrap()
                .when(active, |t| t.font_weight(FontWeight::MEDIUM))
                .text_color(label_color),
        )
}

fn dock_docs_trigger(docs_ref: ElementRef, state: DockState) -> impl IntoElement {
    popover()
        .open(move || Some(state.docs_open.get()))
        .on_open_change(move |ev: &PopoverEvent| {
            if let PopoverEvent::OpenChange(next, reason) = ev {
                if *next || *reason != OpenChangeReason::TriggerPress {
                    state.set_docs_open(*next, docs_ref);
                } else {
                    state.set_docs_open(false, docs_ref);
                }
            }
        })
        .placement(Placement::Bottom)
        .align(Align::Center)
        .offset(px(10.0))
        .margin(px(16.0))
        .close_on_escape(true)
        .close_on_press_outside(true)
        .popup_style(|s| {
            s.rounded(px(18.0))
                .border_1()
                .border_color(tokens::border)
                .bg(tokens::popover)
                .shadow_xl()
                .overflow_hidden()
                .transition()
                .duration(180.0)
                .ease_bezier(0.23, 1.0, 0.32, 1.0)
        })
        .popup_starting_style(|s| s.opacity(0.0).scale(0.98))
        .popup_ending_style(|s| s.opacity(0.0).scale(0.98))
        .trigger(
            dock_item_style(docs_ref, state, true)
                .test_id("dock-docs-trigger")
                .role(AccessibilityRole::Button)
                .label("Docs")
                .focusable(true)
                .child(
                    tokens::text_ui(text("Docs"))
                        .whitespace_nowrap()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(tokens::foreground),
                )
                .child(
                    view()
                        .bind_rotate(&state.chevron_rot)
                        .opacity(0.6)
                        .text_color(tokens::foreground)
                        .child(icon(IconName::ChevronDown, 12.0)),
                ),
        )
        .child(docs_panel(state, docs_ref))
}

fn dock_highlight(state: DockState) -> impl IntoElement {
    let drawer_transition = move || {
        if reduce_motion() || state.instant.get() {
            None
        } else {
            Some(LayoutTransition::new(
                LayoutCurve::bezier(0.32, 0.72, 0.0, 1.0),
                220.0,
            ))
        }
    };
    view()
        .absolute()
        .top(px(4.0))
        .bottom(px(4.0))
        .left(px(0.0))
        .rounded_full()
        .bg(tokens::muted)
        .border_1()
        .border_color(tokens::border)
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .follow(move || state.active_ref.get())
        .follow_transition(drawer_transition)
        .bind_opacity(&state.hl_opacity)
}

fn center_dock(is_lg: Memo<bool>) -> impl IntoElement {
    let state = DockState::new();
    let docs_ref = element_ref();
    view()
        .relative()
        .flex_row()
        .items_center()
        .rounded_full()
        .border_1()
        .border_color(tokens::border)
        .bg(move || tokens::surface().opacity(0.7))
        .p(px(4.0))
        .on_mouse_enter(move |_: &MouseEvent| {
            state.pointer_in.set(true);
            state.sync_opacity();
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            state.pointer_in.set(false);
            state.sync_opacity();
        })
        .child(dock_highlight(state))
        .child(dock_docs_trigger(docs_ref, state))
        .child(dock_link("Components", false, state))
        .child(dock_link("For AI", false, state))
        .child(when(is_lg, move || dock_link("Sponsors", false, state)))
}

fn github_button() -> impl IntoElement {
    link()
        .href(REPO_URL)
        .accessibility_label(format!("GitHub, {GITHUB_STARS} stars"))
        .h(px(32.0))
        .px(px(10.0))
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .rounded_full()
        .text_color(tokens::muted_foreground)
        .hover(|s| s.bg(tokens::muted).text_color(tokens::foreground))
        .active(|s| s.scale(0.96))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .child(brand_mark(BrandMark::GitHub, 16.0, 16.0))
        .child(
            tokens::text_ui(text(GITHUB_STARS))
                .font_weight(FontWeight::MEDIUM)
                .tabular_nums()
                .text_color(tokens::muted_foreground),
        )
}

fn theme_toggle_button() -> impl IntoElement {
    let sweep = use_sweep();
    let fallback_dark = signal(dark());
    let origin_center = stored((1340.0_f32, 32.0_f32));
    let is_dark = move || sweep.map_or_else(|| fallback_dark.get(), |ctrl| ctrl.is_dark());

    button()
        .test_id("theme-toggle")
        .accessibility_label("Toggle theme")
        .accessibility_value(move || {
            let label = if is_dark() { "dark" } else { "light" };
            Some(AccessibilityValue {
                text: Some(std::sync::Arc::from(label)),
                ..AccessibilityValue::default()
            })
        })
        .selected(is_dark)
        .size(px(32.0))
        .items_center()
        .justify_center()
        .rounded_full()
        .text_color(tokens::muted_foreground)
        .hover(|s| s.bg(tokens::muted).text_color(tokens::foreground))
        .active(|s| s.scale(0.95))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .on_layout(move |bounds: &Bounds<Points>| {
            let cx = bounds.origin.x.0 + bounds.size.width.0 * 0.5;
            let cy = bounds.origin.y.0 + bounds.size.height.0 * 0.5;
            origin_center.replace((cx, cy));
        })
        .on_press(move || {
            let next_dark = !is_dark();
            if let Some(ctrl) = sweep {
                ctrl.trigger_theme_sweep(next_dark, origin_center.get());
            } else {
                fallback_dark.set(next_dark);
                set_color_scheme(if next_dark {
                    Appearance::Dark
                } else {
                    Appearance::Light
                });
            }
        })
        .child(when(is_dark, || icon(IconName::Moon, 16.0)).otherwise(|| icon(IconName::Sun, 16.0)))
}

fn mobile_menu_row(
    label: &'static str,
    badge: Option<&'static str>,
    on_close: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .on_press(on_close)
        .w_full()
        .h(px(44.0))
        .px_3()
        .flex_row()
        .items_center()
        .justify_between()
        .rounded_lg()
        .hover(|s| s.bg(tokens::muted))
        .child(tokens::text_body(text(label)).text_color(tokens::foreground))
        .child(badge.map(|b| {
            tokens::text_caption(text(b))
                .font_family(mono_font)
                .text_color(tokens::muted_foreground)
        }))
}

fn mobile_frameworks_section() -> impl IntoElement {
    view()
        .gap_1()
        .child(
            tokens::text_caption(text("Framework"))
                .px_3()
                .pb_1()
                .font_weight(FontWeight::MEDIUM)
                .text_color(tokens::muted_foreground),
        )
        .children(FRAMEWORKS.iter().map(|fw| {
            view()
                .h(px(40.0))
                .px_3()
                .flex_row()
                .items_center()
                .gap_2()
                .text_color(move || {
                    if fw.ready {
                        tokens::foreground()
                    } else {
                        tokens::faint()
                    }
                })
                .child(brand_mark(fw.mark, 16.0, 16.0))
                .child(tokens::text_body(text(fw.name)).flex_1())
                .child(
                    (!fw.ready)
                        .then(|| tokens::text_caption(text("Soon")).text_color(tokens::faint)),
                )
        }))
}

fn mobile_docs_section(close: impl Fn() + Copy + 'static) -> impl IntoElement {
    view()
        .gap_1()
        .child(
            tokens::text_caption(text("Docs"))
                .px_3()
                .pb_1()
                .font_weight(FontWeight::MEDIUM)
                .text_color(tokens::muted_foreground),
        )
        .children(
            GET_STARTED_PAGES
                .iter()
                .map(|p| mobile_menu_row(p.title, None, close)),
        )
        .child(mobile_menu_row(
            "Changelog",
            Some(if VERSION == "3.4" { "v3.4" } else { VERSION }),
            close,
        ))
        .child(mobile_menu_row("Sponsors", None, close))
}

fn mobile_components_section(close: impl Fn() + Copy + 'static) -> impl IntoElement {
    view()
        .gap_1()
        .child(
            tokens::text_caption(text("Components"))
                .px_3()
                .pb_1()
                .font_weight(FontWeight::MEDIUM)
                .text_color(tokens::muted_foreground),
        )
        .children(
            CATALOG
                .iter()
                .map(|c| mobile_menu_row(c.title, None, close)),
        )
}

fn mobile_menu_dialog(open: Signal<bool>) -> impl IntoElement {
    let close = move || open.set(false);
    when(open, move || {
        dialog()
            .presentation(ModalPresentation::FullScreen)
            .on_cancel(close)
            .flex_1()
            .bg(tokens::background)
            .child(
                view()
                    .flex_1()
                    .child(
                        view()
                            .h(px(65.0))
                            .border_b_1()
                            .border_color(tokens::rail)
                            .px_4()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(brand_block())
                            .child(
                                button()
                                    .accessibility_label("Close")
                                    .size(px(32.0))
                                    .items_center()
                                    .justify_center()
                                    .rounded_full()
                                    .hover(|s| s.bg(tokens::muted))
                                    .on_press(close)
                                    .child(icon(IconName::X, 16.0)),
                            ),
                    )
                    .child(
                        scroll().flex_1().child(
                            view()
                                .px_4()
                                .pt_6()
                                .pb_10()
                                .gap_6()
                                .child(mobile_frameworks_section())
                                .child(mobile_docs_section(close))
                                .child(mobile_components_section(close)),
                        ),
                    ),
            )
    })
}

/// Sticky 65pt top header shared across the `1320px` rail column.
pub fn site_header(is_sm: Memo<bool>, is_md: Memo<bool>, is_lg: Memo<bool>) -> impl IntoElement {
    let mobile_open = signal(false);

    view()
        .w_full()
        .z_index(40)
        .border_b_1()
        .border_color(tokens::rail)
        .bg(move || tokens::background().opacity(0.92))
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
                        .h(px(64.0))
                        .border_l_1()
                        .border_r_1()
                        .border_color(tokens::rail)
                        .px(move || if is_sm.get() { px(24.0) } else { px(16.0) })
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(rivets(&[RivetCorner::BottomLeft, RivetCorner::BottomRight]))
                        .child(brand_block())
                        .child(when(is_md, move || center_dock(is_lg)))
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(github_button())
                                .child(theme_toggle_button())
                                .child(when(
                                    move || !is_md.get(),
                                    move || {
                                        button()
                                            .accessibility_label("Menu")
                                            .size(px(32.0))
                                            .items_center()
                                            .justify_center()
                                            .rounded_full()
                                            .text_color(tokens::muted_foreground)
                                            .hover(|s| s.bg(tokens::muted))
                                            .on_press(move || mobile_open.set(true))
                                            .child(icon(IconName::Menu, 16.0))
                                    },
                                )),
                        ),
                ),
        )
        .child(mobile_menu_dialog(mobile_open))
}
