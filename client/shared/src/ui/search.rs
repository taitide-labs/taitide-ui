//! Multi-layer Liquid Glass search field (`GlassSearch`) with budding layer droplets.

mod glass;
mod model;

#[cfg(test)]
mod tests;

use std::rc::Rc;
use std::time::Duration;

use nsh_base::input;
use nsh_core::keymap::When;
use nsh_core::prelude::*;

use self::glass::{
    DROP_GAP_PT, DropletAnim, HEIGHT_PT, MAX_DROPLETS, PAD_PT, SEARCH_OPTICS, UNIT_PT_PER_DU,
    animate_droplets, animate_host_height, search_glass_underlay,
};
use self::model::{
    RankedRow, ResolveCallback, SearchResponder, completion_for, compute_ranked_rows,
};
use crate::icons::{IconName, icon};
use crate::motion::{GlassTempo, LIGHT_FADE, animate_spring, glass_tempo};
use crate::tokens::{brand, foreground, muted_foreground, text_caption, text_ui};
use crate::ui::glass_layer::{GlassLayerController, GlassMaterial};

pub use self::model::{GlassSearchAction, GlassSearchItem, GlassSearchLayer, SearchAsyncFn};

type ActionCallback = Rc<dyn Fn(GlassSearchAction)>;
type QueryCallback = Rc<dyn Fn(String)>;
type LayerCallback = Rc<dyn Fn(Option<SharedString>)>;

const BODY_MIN_PT: f32 = 120.0;
const MELT_DELAY_MS: u64 = 91;

/// Builder for the Liquid Glass multi-layer search component (`GlassSearch`).
#[derive(Clone)]
pub struct GlassSearch {
    layers: Vec<GlassSearchLayer>,
    label: SharedString,
    placeholder: Reactive<SharedString>,
    default_layer: Option<SharedString>,
    layers_after_ms: u64,
    empty_text: SharedString,
    limit: usize,
    material: GlassMaterial,
    tempo: Option<GlassTempo>,
    max_width: Option<Length>,
    full_width: bool,
    on_action: Option<ActionCallback>,
    on_query_change: Option<QueryCallback>,
    on_layer_change: Option<LayerCallback>,
}

/// Creates a new [`GlassSearch`] with the provided searchable `layers`.
pub fn glass_search(layers: impl Into<Vec<GlassSearchLayer>>) -> GlassSearch {
    GlassSearch {
        layers: layers.into(),
        label: "Search".into(),
        placeholder: Reactive::Static("Search".into()),
        default_layer: None,
        layers_after_ms: 2000,
        empty_text: "No results".into(),
        limit: 50,
        material: GlassMaterial::Frosted,
        tempo: None,
        max_width: Some(px(448.0).into()),
        full_width: true,
        on_action: None,
        on_query_change: None,
        on_layer_change: None,
    }
}

impl GlassSearch {
    /// Sets the accessible name of the search field.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Sets a static or reactive placeholder (e.g. `Opened Notes. Search again`).
    pub fn placeholder(mut self, placeholder: impl IntoReactive<SharedString>) -> Self {
        self.placeholder = placeholder.into_reactive();
        self
    }

    /// Narrows the search initially to a single layer by `value`.
    pub fn default_layer(mut self, layer: Option<SharedString>) -> Self {
        self.default_layer = layer;
        self
    }

    /// Delay in milliseconds while focused or hovered and empty before layer droplets bud off.
    pub fn layers_after_ms(mut self, ms: u64) -> Self {
        self.layers_after_ms = ms;
        self
    }

    /// Message displayed when no items match the active query.
    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_text = text.into();
        self
    }

    /// Maximum number of results displayed at once.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }

    /// Sets the Liquid Glass material mode.
    pub fn material(mut self, material: GlassMaterial) -> Self {
        self.material = material;
        self
    }

    /// Overrides the global motion tempo (`Default` or `Quick`).
    pub fn tempo(mut self, tempo: GlassTempo) -> Self {
        self.tempo = Some(tempo);
        self
    }

    /// Sets maximum container width (`448pt` by default).
    pub fn max_w(mut self, width: impl Into<Length>) -> Self {
        self.max_width = Some(width.into());
        self
    }

    /// Controls whether the bar stretches to fill available width (`true` by default).
    pub fn w_full(mut self, full: bool) -> Self {
        self.full_width = full;
        self
    }

    /// Registers callback invoked when a result row is selected or submitted.
    pub fn on_action(mut self, f: impl Fn(GlassSearchAction) + 'static) -> Self {
        self.on_action = Some(Rc::new(f));
        self
    }

    /// Registers callback invoked whenever the search query changes.
    pub fn on_query_change(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_query_change = Some(Rc::new(f));
        self
    }

    /// Registers callback invoked whenever the active layer filter changes.
    pub fn on_layer_change(mut self, f: impl Fn(Option<SharedString>) + 'static) -> Self {
        self.on_layer_change = Some(Rc::new(f));
        self
    }
}

impl IntoElement for GlassSearch {
    fn into_element(self) -> AnyElement {
        render_search(&self)
    }
}

#[derive(Clone)]
struct SearchState {
    layers: Vec<GlassSearchLayer>,
    query: Signal<String>,
    chosen_layer: Signal<Option<SharedString>>,
    remote: Signal<Vec<(SharedString, Vec<GlassSearchItem>)>>,
    waiting: Signal<usize>,
    highlighted: Signal<usize>,
    focused: Signal<bool>,
    hovered: Signal<bool>,
    rested: Signal<bool>,
    melting: Signal<bool>,
    host_w: Signal<f32>,
    shader_ready: Signal<bool>,
    input_ref: ElementRef,
    ctrl: GlassLayerController,
    droplets: [DropletAnim; MAX_DROPLETS],
    drop_count: AnimatedValue,
    host_h: AnimatedValue,
    on_action: Option<ActionCallback>,
    on_query_change: Option<QueryCallback>,
    on_layer_change: Option<LayerCallback>,
}

fn render_search(cfg: &GlassSearch) -> AnyElement {
    let state = SearchState {
        layers: cfg.layers.clone(),
        query: signal(String::new()),
        chosen_layer: signal(cfg.default_layer.clone()),
        remote: signal(Vec::new()),
        waiting: signal(0),
        highlighted: signal(0),
        focused: signal(false),
        hovered: signal(false),
        rested: signal(false),
        melting: signal(false),
        host_w: signal(360.0),
        shader_ready: signal(false),
        input_ref: element_ref(),
        ctrl: GlassLayerController::new(360.0, HEIGHT_PT, PAD_PT, SEARCH_OPTICS.frost_cover),
        droplets: [
            DropletAnim::new(),
            DropletAnim::new(),
            DropletAnim::new(),
            DropletAnim::new(),
        ],
        drop_count: animated_value(0.0),
        host_h: animated_value(HEIGHT_PT),
        on_action: cfg.on_action.clone(),
        on_query_change: cfg.on_query_change.clone(),
        on_layer_change: cfg.on_layer_change.clone(),
    };

    let active =
        computed(move || !state.query.get().is_empty() || state.chosen_layer.get().is_some());
    setup_async_layer_effect(&state, active);
    let results = setup_results_memo(&state, active, cfg.limit);
    let fit_count = setup_droplet_effects(&state, active, cfg.layers_after_ms);
    let is_open = computed(move || {
        active.get() && (!results.with(|(rows, _)| rows.is_empty()) || state.waiting.get() == 0)
    });
    setup_height_effect(&state, is_open, results, cfg.tempo);
    setup_keyboard_effect(&state, results, is_open);

    let bar_row = build_top_row(cfg, &state, results, is_open, fit_count);
    let dropdown_body = build_dropdown(cfg, &state, results, is_open);
    let droplet_buttons = build_droplet_buttons(&state, fit_count, active);

    let shader_ready = state.shader_ready;
    let host_w = state.host_w;
    let ctrl = state.ctrl;
    let hovered = state.hovered;

    view()
        .relative()
        .when(cfg.full_width, |v| v.w_full())
        .when_some(cfg.max_width, |v, mw| v.max_w(mw))
        .h(px(HEIGHT_PT))
        .on_layout(move |bounds: &Bounds<Points>| {
            let w = bounds.size.width.0.max(120.0);
            if (host_w.get_untracked() - w).abs() > 0.25 {
                host_w.set(w);
            }
            ctrl.cx.set(PAD_PT + w * 0.5);
            ctrl.unit.set(UNIT_PT_PER_DU);
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| {
            hovered.set(false);
            animate_spring(&ctrl.light_mix, 0.0, LIGHT_FADE);
        })
        .on_mouse_move(move |e: &MouseEvent| ctrl.on_mouse_move(e.position))
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .rounded(px(24.0))
                .style_with(move |s| {
                    if shader_ready.get() {
                        s.bg(transparent_black())
                    } else {
                        s.bg(fallback_bg())
                            .border_1()
                            .border_color(fallback_border())
                    }
                })
                .child(search_glass_underlay(
                    ctrl,
                    state.droplets,
                    state.drop_count,
                    cfg.material,
                    shader_ready,
                ))
                .child(bar_row)
                .child(dropdown_body)
                .child(droplet_buttons),
        )
        .into_element()
}

fn setup_async_layer_effect(state: &SearchState, active: Memo<bool>) {
    let gen_store = stored(0_u64);
    let layers = state.layers.clone();
    let query_sig = state.query;
    let chosen_sig = state.chosen_layer;
    let remote_sig = state.remote;
    let waiting_sig = state.waiting;

    effect(move || {
        let next_gen = gen_store.get().wrapping_add(1);
        gen_store.replace(next_gen);

        if !active.get() {
            remote_sig.set(Vec::new());
            waiting_sig.set(0);
            return;
        }
        let q = query_sig.get();
        let chosen = chosen_sig.get();
        let asked: Vec<GlassSearchLayer> = layers
            .iter()
            .filter(|l| l.search.is_some() && chosen.as_ref().is_none_or(|c| c == &l.value))
            .cloned()
            .collect();
        if asked.is_empty() {
            waiting_sig.set(0);
            return;
        }
        waiting_sig.set(asked.len());
        for layer in asked {
            let Some(search_fn) = layer.search.clone() else {
                continue;
            };
            let deliver: ResolveCallback = Rc::new(move |key, items| {
                let own_key = SharedString::from(key.to_owned());
                remote_sig.update(move |list| {
                    list.retain(|(k, _)| *k != own_key);
                    list.push((own_key.clone(), items));
                });
            });
            let finish: Rc<dyn Fn()> = Rc::new(move || {
                waiting_sig.update(|n| *n = n.saturating_sub(1));
            });
            let responder =
                SearchResponder::new(next_gen, gen_store, layer.value.clone(), deliver, finish);
            search_fn(q.clone(), responder);
        }
    });
}

fn setup_results_memo(
    state: &SearchState,
    active: Memo<bool>,
    limit: usize,
) -> Memo<(Vec<RankedRow>, Vec<GlassSearchLayer>)> {
    let layers = state.layers.clone();
    let query = state.query;
    let chosen = state.chosen_layer;
    let remote = state.remote;
    let highlighted = state.highlighted;
    computed(move || {
        if !active.get() {
            return (Vec::new(), Vec::new());
        }
        let q = query.get();
        let c = chosen.get();
        let r = remote.get();
        let res = compute_ranked_rows(&layers, c.as_deref(), &q, &r, limit);
        untracked(|| {
            if highlighted.get_untracked() >= res.0.len() {
                highlighted.set(0);
            }
        });
        res
    })
}

fn setup_droplet_effects(
    state: &SearchState,
    active: Memo<bool>,
    layers_after_ms: u64,
) -> Memo<usize> {
    let total_layers = state.layers.len();
    let host_w = state.host_w;
    let fit_count = computed(move || {
        if total_layers <= 1 {
            return 0;
        }
        let max_fit = ((host_w.get() - BODY_MIN_PT) / (HEIGHT_PT + DROP_GAP_PT)).floor() as isize;
        let fit = max_fit.clamp(0, MAX_DROPLETS as isize) as usize;
        if fit < 2 { 0 } else { fit.min(total_layers) }
    });

    let focused = state.focused;
    let hovered = state.hovered;
    let rested = state.rested;
    let timer_gen = stored(0_u64);

    effect(move || {
        let waitable = (focused.get() || hovered.get()) && !active.get() && fit_count.get() > 0;
        let gen_id = timer_gen.get().wrapping_add(1);
        timer_gen.replace(gen_id);
        if !waitable {
            rested.set(false);
            return;
        }
        if layers_after_ms == 0 {
            rested.set(true);
            return;
        }
        drop(set_timeout(
            Duration::from_millis(layers_after_ms),
            move || {
                if timer_gen.get() == gen_id {
                    rested.set(true);
                }
            },
        ));
    });

    let was_apart = stored(false);
    let melt_gen = stored(0_u64);
    let melting = state.melting;
    let ctrl = state.ctrl;
    let droplets = state.droplets;
    let drop_count = state.drop_count;

    effect(move || {
        let apart = (focused.get() || hovered.get())
            && !active.get()
            && rested.get()
            && fit_count.get() > 0;
        let prev = was_apart.replace(apart);
        if prev && !apart {
            let id = melt_gen.get().wrapping_add(1);
            melt_gen.replace(id);
            melting.set(true);
            drop(set_timeout(
                Duration::from_millis(MELT_DELAY_MS),
                move || {
                    if melt_gen.get() == id {
                        melting.set(false);
                    }
                },
            ));
        } else if apart {
            melt_gen.replace(melt_gen.get().wrapping_add(1));
            melting.set(false);
        }
        let width = host_w.get();
        let count = fit_count.get();
        if !apart && !prev {
            drop_count.set(0.0);
            return;
        }
        animate_droplets(ctrl, &droplets, drop_count, apart, count, width);
    });

    fit_count
}

fn setup_height_effect(
    state: &SearchState,
    is_open: Memo<bool>,
    results: Memo<(Vec<RankedRow>, Vec<GlassSearchLayer>)>,
    tempo_override: Option<GlassTempo>,
) {
    let ctrl = state.ctrl;
    let host_h = state.host_h;
    let melting = state.melting;
    let chosen_layer = state.chosen_layer;
    let waiting = state.waiting;
    let was_open = stored(false);
    let last_target_h = stored(HEIGHT_PT);

    effect(move || {
        let open = is_open.get();
        let melt = melting.get();
        let quick = tempo_override.unwrap_or_else(glass_tempo) == GlassTempo::Quick;
        let target_h = if open && !melt {
            let (rows_len, chips_len) = results.with(|(rows, chips)| (rows.len(), chips.len()));
            let show_chips = chosen_layer.get().is_none() && chips_len > 1;
            let chips_h = if show_chips { 38.0 } else { 0.0 };
            let list_h = if rows_len > 0 {
                rows_len as f32 * 52.0 + 14.0
            } else if waiting.get() == 0 {
                64.0
            } else {
                0.0
            };
            HEIGHT_PT + 1.0 + chips_h + list_h
        } else {
            HEIGHT_PT
        };
        let opening = open && !was_open.replace(open);
        if !open {
            was_open.replace(false);
        }
        let prev_h = last_target_h.replace(target_h);
        if (target_h - prev_h).abs() < 0.5 {
            return;
        }
        animate_host_height(
            ctrl,
            host_h,
            target_h,
            opening || target_h > HEIGHT_PT,
            quick,
        );
    });
}

fn setup_keyboard_effect(
    state: &SearchState,
    results: Memo<(Vec<RankedRow>, Vec<GlassSearchLayer>)>,
    is_open: Memo<bool>,
) {
    let focused = state.focused;
    let query = state.query;
    let chosen_layer = state.chosen_layer;
    let highlighted = state.highlighted;
    let on_action = state.on_action.clone();
    let on_query = state.on_query_change.clone();
    let on_layer = state.on_layer_change.clone();

    effect(move || {
        if !focused.get() {
            return;
        }
        bind_search_key("down", true, move || {
            let len = results.with_untracked(|(rows, _)| rows.len());
            if len > 0 {
                highlighted.update(|i| *i = (*i + 1) % len);
            }
        });
        bind_search_key("up", true, move || {
            let len = results.with_untracked(|(rows, _)| rows.len());
            if len > 0 {
                highlighted.update(|i| *i = if *i == 0 { len - 1 } else { *i - 1 });
            }
        });
        let q_tab = on_query.clone();
        bind_search_key("tab", false, move || {
            accept_completion(query, results, q_tab.as_ref());
        });
        let q_right = on_query.clone();
        bind_search_key("right", false, move || {
            accept_completion(query, results, q_right.as_ref());
        });
        let q_bs = on_query.clone();
        let l_bs = on_layer.clone();
        bind_search_key("backspace", false, move || {
            if query.get_untracked().is_empty() && chosen_layer.get_untracked().is_some() {
                chosen_layer.set(None);
                if let Some(cb) = &l_bs {
                    cb(None);
                }
                if let Some(cb) = &q_bs {
                    cb(String::new());
                }
            }
        });
        let q_esc = on_query.clone();
        let l_esc = on_layer.clone();
        bind_search_key("escape", false, move || {
            if !query.get_untracked().is_empty() {
                query.set(String::new());
                if let Some(cb) = &q_esc {
                    cb(String::new());
                }
            } else if chosen_layer.get_untracked().is_some() {
                chosen_layer.set(None);
                if let Some(cb) = &l_esc {
                    cb(None);
                }
            }
        });
        let act_enter = on_action.clone();
        let q_enter = on_query.clone();
        bind_search_key("enter", false, move || {
            if !is_open.get_untracked() {
                return;
            }
            let idx = highlighted.get_untracked();
            let row = results.with_untracked(|(rows, _)| rows.get(idx).cloned());
            if let Some(row) = row {
                activate_row(&row, query, act_enter.as_ref(), q_enter.as_ref());
            }
        });
    });
}

fn bind_search_key(keystroke: &str, repeat: bool, handler: impl Fn() + 'static) {
    on_key_with(
        keystroke,
        KeyOptions {
            when: When::Always,
            repeat,
            for_focus: true,
            ..Default::default()
        },
        move |_| handler(),
    );
}

fn accept_completion(
    query: Signal<String>,
    results: Memo<(Vec<RankedRow>, Vec<GlassSearchLayer>)>,
    on_query: Option<&QueryCallback>,
) {
    let q = query.get_untracked();
    let completed = results.with_untracked(|(rows, _)| {
        let top = rows.first()?;
        let (rest, _) = completion_for(Some(top), &q)?;
        Some(format!("{q}{rest}"))
    });
    if let Some(next) = completed {
        query.set(next.clone());
        if let Some(cb) = on_query {
            cb(next);
        }
    }
}

fn activate_row(
    row: &RankedRow,
    query: Signal<String>,
    on_action: Option<&ActionCallback>,
    on_query: Option<&QueryCallback>,
) {
    if row.item.disabled {
        return;
    }
    if let Some(cb) = on_action {
        cb(GlassSearchAction {
            item_value: row.item.value.clone(),
            item_label: row.item.label.clone(),
            layer_value: row.layer.value.clone(),
            layer_label: row.layer.label.clone(),
        });
    }
    query.set(String::new());
    if let Some(cb) = on_query {
        cb(String::new());
    }
}

fn build_top_row(
    cfg: &GlassSearch,
    state: &SearchState,
    results: Memo<(Vec<RankedRow>, Vec<GlassSearchLayer>)>,
    is_open: Memo<bool>,
    fit_count: Memo<usize>,
) -> AnyElement {
    let query = state.query;
    let chosen_layer = state.chosen_layer;
    let focused = state.focused;
    let hovered = state.hovered;
    let rested = state.rested;
    let melting = state.melting;
    let input_ref = state.input_ref;
    let layers = state.layers.clone();
    let on_layer = state.on_layer_change.clone();

    let apart_sig = computed(move || {
        (focused.get() || hovered.get())
            && query.get().is_empty()
            && chosen_layer.get().is_none()
            && rested.get()
            && fit_count.get() > 0
    });

    let active_layer_obj = computed(move || {
        let val = chosen_layer.get()?;
        layers.iter().find(|l| l.value == val).cloned()
    });

    view()
        .w_full()
        .h(px(HEIGHT_PT))
        .pl(px(16.0))
        .style_with(move |s| {
            let pad_r = if apart_sig.get() {
                fit_count.get() as f32 * (HEIGHT_PT + DROP_GAP_PT) + 8.0
            } else {
                14.0
            };
            s.pr(px(pad_r))
        })
        .flex_row()
        .items_center()
        .gap(px(10.0))
        .on_press(move |_: &PressEvent| input_ref.focus())
        .child(
            icon(IconName::Search, 18.0)
                .opacity(0.6)
                .text_color(foreground)
                .accessibility_elements_hidden(true),
        )
        .child(when(
            move || active_layer_obj.get().is_some(),
            move || render_chosen_chip(active_layer_obj, chosen_layer, input_ref, on_layer.clone()),
        ))
        .child(build_top_input_field(cfg, state, results, is_open))
        .child(when(
            move || is_open.get() && !melting.get() && results.with(|(r, _)| !r.is_empty()),
            move || {
                let top_icon = results
                    .with(|(rows, _)| rows.first().map(|r| r.item.icon.unwrap_or(r.layer.icon)))
                    .unwrap_or(IconName::Search);
                icon(top_icon, 18.0)
                    .text_color(foreground)
                    .accessibility_elements_hidden(true)
            },
        ))
        .into_element()
}

fn build_top_input_field(
    cfg: &GlassSearch,
    state: &SearchState,
    results: Memo<(Vec<RankedRow>, Vec<GlassSearchLayer>)>,
    is_open: Memo<bool>,
) -> AnyElement {
    let query = state.query;
    let focused = state.focused;
    let input_ref = state.input_ref;
    let placeholder = cfg.placeholder.clone();
    let label = cfg.label.clone();
    let on_query = state.on_query_change.clone();
    let on_query_sub = on_query.clone();
    let on_action = state.on_action.clone();
    let highlighted = state.highlighted;
    let comp_memo = computed(move || {
        let q = query.get();
        results.with(|(rows, _)| completion_for(rows.first(), &q))
    });

    view()
        .relative()
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .justify_center()
        .child(
            input()
                .element_ref(&input_ref)
                .w_full()
                .h_full()
                .text_size(px(15.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(foreground)
                .placeholder_color(move || color(muted_foreground()))
                .caret_color(move || color(brand()))
                .value(query)
                .placeholder(computed(move || placeholder.get().to_string()))
                .label(label)
                .on_focus(move || focused.set(true))
                .on_blur(move || focused.set(false))
                .on_change(move |next: &str| {
                    query.set(next.to_owned());
                    if let Some(cb) = &on_query {
                        cb(next.to_owned());
                    }
                })
                .on_submit(move |_: &str| {
                    if !is_open.get_untracked() {
                        return;
                    }
                    let idx = highlighted.get_untracked();
                    let row = results.with_untracked(|(rows, _)| rows.get(idx).cloned());
                    if let Some(row) = row {
                        activate_row(&row, query, on_action.as_ref(), on_query_sub.as_ref());
                    }
                }),
        )
        .child(when(
            move || comp_memo.get().is_some(),
            move || {
                view()
                    .absolute()
                    .top(px(0.0))
                    .bottom(px(0.0))
                    .left(px(0.0))
                    .right(px(0.0))
                    .flex_row()
                    .items_center()
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .child(
                        text(move || query.get())
                            .text_size(px(15.0))
                            .font_weight(FontWeight::MEDIUM)
                            .opacity(0.0),
                    )
                    .child(
                        text(move || comp_memo.get().map(|(rest, _)| rest).unwrap_or_default())
                            .text_size(px(15.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(foreground),
                    )
                    .child(
                        text(move || {
                            comp_memo
                                .get()
                                .map(|(_, layer_lbl)| format!(" — {layer_lbl}"))
                                .unwrap_or_default()
                        })
                        .text_size(px(15.0))
                        .text_color(muted_foreground),
                    )
            },
        ))
        .into_element()
}

fn render_chosen_chip(
    active_layer_obj: Memo<Option<GlassSearchLayer>>,
    chosen_layer: Signal<Option<SharedString>>,
    input_ref: ElementRef,
    on_layer: Option<LayerCallback>,
) -> AnyElement {
    view()
        .h(px(28.0))
        .px(px(10.0))
        .rounded_full()
        .bg(chip_bg)
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .cursor(Cursor::Pointer)
        .role(AccessibilityRole::Button)
        .label(move || active_layer_obj.get().map(|l| l.label).unwrap_or_default())
        .on_press(move || {
            chosen_layer.set(None);
            if let Some(cb) = &on_layer {
                cb(None);
            }
            input_ref.focus();
        })
        .child(
            icon(
                active_layer_obj
                    .get_untracked()
                    .map(|l| l.icon)
                    .unwrap_or(IconName::Search),
                14.0,
            )
            .text_color(foreground),
        )
        .child(
            text(move || active_layer_obj.get().map(|l| l.label).unwrap_or_default())
                .map(text_ui)
                .font_weight(FontWeight::MEDIUM)
                .text_color(foreground),
        )
        .into_element()
}

fn build_dropdown(
    cfg: &GlassSearch,
    state: &SearchState,
    results: Memo<(Vec<RankedRow>, Vec<GlassSearchLayer>)>,
    is_open: Memo<bool>,
) -> AnyElement {
    let melting = state.melting;
    let chosen_layer = state.chosen_layer;
    let waiting = state.waiting;
    let highlighted = state.highlighted;
    let query = state.query;
    let input_ref = state.input_ref;
    let empty_text = cfg.empty_text.clone();
    let on_action = state.on_action.clone();
    let on_query = state.on_query_change.clone();
    let on_layer = state.on_layer_change.clone();

    when(
        move || is_open.get() && !melting.get(),
        move || {
            let on_action = on_action.clone();
            let on_query = on_query.clone();
            let on_layer = on_layer.clone();
            let empty_text = empty_text.clone();
            view()
                .w_full()
                .flex_col()
                .child(view().mx_4().h(px(1.0)).bg(divider_bg))
                .child(when(
                    move || {
                        chosen_layer.get().is_none() && results.with(|(_, chips)| chips.len() > 1)
                    },
                    move || render_chip_bar(results, chosen_layer, input_ref, on_layer.clone()),
                ))
                .child(when(
                    move || results.with(|(rows, _)| !rows.is_empty()),
                    move || {
                        let on_action = on_action.clone();
                        let on_query = on_query.clone();
                        view().p(px(6.0)).flex_col().gap(px(2.0)).child(each(
                            move || {
                                let show_layer = chosen_layer.get().is_none();
                                results.with(|(rows, _)| {
                                    rows.iter()
                                        .enumerate()
                                        .map(|(idx, row)| (idx, row.clone(), show_layer))
                                        .collect::<Vec<_>>()
                                })
                            },
                            |item: &(usize, RankedRow, bool)| item.1.key.clone(),
                            move |item_sig, _| {
                                let (idx, row, show_layer) = item_sig.get_untracked();
                                render_result_row(
                                    idx,
                                    &row,
                                    show_layer,
                                    highlighted,
                                    query,
                                    on_action.clone(),
                                    on_query.clone(),
                                )
                            },
                        ))
                    },
                ))
                .child(when(
                    move || waiting.get() == 0 && results.with(|(rows, _)| rows.is_empty()),
                    move || {
                        view().px_4().py_6().items_center().child(
                            text(empty_text.clone())
                                .map(text_ui)
                                .text_color(muted_foreground),
                        )
                    },
                ))
        },
    )
    .into_element()
}

fn render_chip_bar(
    results: Memo<(Vec<RankedRow>, Vec<GlassSearchLayer>)>,
    chosen_layer: Signal<Option<SharedString>>,
    input_ref: ElementRef,
    on_layer: Option<LayerCallback>,
) -> AnyElement {
    view()
        .w_full()
        .px_3()
        .pt(px(10.0))
        .flex_row()
        .gap(px(6.0))
        .child(each(
            move || results.with(|(_, chips)| chips.clone()),
            |layer: &GlassSearchLayer| layer.value.clone(),
            move |layer_sig, _| {
                let layer = layer_sig.get_untracked();
                let val = layer.value.clone();
                let on_layer = on_layer.clone();
                view()
                    .h(px(28.0))
                    .px(px(10.0))
                    .rounded_full()
                    .bg(chip_bg)
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .cursor(Cursor::Pointer)
                    .role(AccessibilityRole::Button)
                    .label(layer.label.clone())
                    .on_press(move || {
                        chosen_layer.set(Some(val.clone()));
                        if let Some(cb) = &on_layer {
                            cb(Some(val.clone()));
                        }
                        input_ref.focus();
                    })
                    .child(icon(layer.icon, 14.0).text_color(foreground))
                    .child(
                        text(layer.label)
                            .map(text_ui)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(foreground),
                    )
                    .into_element()
            },
        ))
        .into_element()
}

fn render_result_row(
    idx: usize,
    row: &RankedRow,
    show_layer: bool,
    highlighted: Signal<usize>,
    query: Signal<String>,
    on_action: Option<ActionCallback>,
    on_query: Option<QueryCallback>,
) -> AnyElement {
    let row_for_press = row.clone();
    let item_icon = row.item.icon.unwrap_or(row.layer.icon);
    let label_str = row.item.label.clone();
    let desc_check = row.item.description.clone();
    let desc_str = row.item.description.clone();
    let layer_str = row.layer.label.clone();

    view()
        .min_h(px(44.0))
        .px(px(10.0))
        .py(px(6.0))
        .rounded(px(16.0))
        .flex_row()
        .items_center()
        .gap_3()
        .cursor(Cursor::Pointer)
        .role(AccessibilityRole::Button)
        .label(label_str.clone())
        .style_with(move |s| {
            if highlighted.get() == idx {
                s.bg(highlight_bg())
            } else {
                s
            }
        })
        .on_mouse_enter(move |_: &MouseEvent| highlighted.set(idx))
        .on_press(move || {
            activate_row(&row_for_press, query, on_action.as_ref(), on_query.as_ref());
        })
        .child(
            view()
                .w(px(28.0))
                .h(px(28.0))
                .items_center()
                .justify_center()
                .child(icon(item_icon, 18.0).text_color(foreground)),
        )
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_col()
                .child(
                    text(label_str)
                        .text_size(px(15.0))
                        .line_height(px(20.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(foreground),
                )
                .child(when(
                    move || desc_check.is_some(),
                    move || {
                        text(desc_str.clone().unwrap_or_default())
                            .map(text_caption)
                            .text_color(muted_foreground)
                    },
                )),
        )
        .child(when(
            move || show_layer,
            move || {
                text(layer_str.clone())
                    .map(text_caption)
                    .text_color(muted_foreground)
            },
        ))
        .into_element()
}

fn build_droplet_buttons(
    state: &SearchState,
    fit_count: Memo<usize>,
    active: Memo<bool>,
) -> AnyElement {
    let focused = state.focused;
    let hovered = state.hovered;
    let rested = state.rested;
    let chosen_layer = state.chosen_layer;
    let input_ref = state.input_ref;
    let shader_ready = state.shader_ready;
    let layers = state.layers.clone();
    let droplets = state.droplets;
    let on_layer = state.on_layer_change.clone();

    let apart = computed(move || {
        (focused.get() || hovered.get()) && !active.get() && rested.get() && fit_count.get() > 0
    });

    view()
        .absolute()
        .top(px(0.0))
        .right(px(0.0))
        .left(px(0.0))
        .h(px(HEIGHT_PT))
        .pointer_events(PointerEvents::BoxNone)
        .child(each(
            move || {
                let n = fit_count.get();
                layers
                    .iter()
                    .take(n)
                    .enumerate()
                    .map(|(i, l)| (i, n, l.clone()))
                    .collect::<Vec<_>>()
            },
            |entry: &(usize, usize, GlassSearchLayer)| entry.2.value.clone(),
            move |entry_sig, _| {
                let (idx, total, layer) = entry_sig.get_untracked();
                let d = droplets.get(idx).copied().unwrap_or_else(DropletAnim::new);
                let right_pt =
                    total.saturating_sub(1).saturating_sub(idx) as f32 * (HEIGHT_PT + DROP_GAP_PT);
                let val = layer.value.clone();
                let on_layer = on_layer.clone();

                view()
                    .absolute()
                    .top(px(0.0))
                    .right(px(right_pt))
                    .w(px(HEIGHT_PT))
                    .h(px(HEIGHT_PT))
                    .rounded_full()
                    .items_center()
                    .justify_center()
                    .cursor(Cursor::Pointer)
                    .role(AccessibilityRole::Button)
                    .label(layer.label)
                    .accessibility_elements_hidden(move || !apart.get())
                    .bind_translate_x(&d.btn_x)
                    .style_with(move |s| {
                        let s = if apart.get() {
                            s
                        } else {
                            s.pointer_events(PointerEvents::None)
                        };
                        if !shader_ready.get() && apart.get() {
                            s.bg(fallback_bg())
                                .border_1()
                                .border_color(fallback_border())
                        } else {
                            s
                        }
                    })
                    .on_press(move || {
                        if !apart.get_untracked() {
                            return;
                        }
                        chosen_layer.set(Some(val.clone()));
                        if let Some(cb) = &on_layer {
                            cb(Some(val.clone()));
                        }
                        input_ref.focus();
                    })
                    .child(
                        view()
                            .bind_opacity(&d.icon_opacity)
                            .bind_scale(&d.icon_scale)
                            .child(icon(layer.icon, 20.0).text_color(foreground)),
                    )
                    .into_element()
            },
        ))
        .into_element()
}

fn fallback_bg() -> AdaptiveColor {
    AdaptiveColor::new(rgba(0xffffffb3), rgba(0x171717b3))
}

fn fallback_border() -> AdaptiveColor {
    AdaptiveColor::new(rgba(0x0000001a), rgba(0xffffff26))
}

fn chip_bg() -> AdaptiveColor {
    AdaptiveColor::new(rgba(0x00000014), rgba(0xffffff1a))
}

fn divider_bg() -> AdaptiveColor {
    AdaptiveColor::new(rgba(0x00000014), rgba(0xffffff1a))
}

fn highlight_bg() -> AdaptiveColor {
    AdaptiveColor::new(rgba(0x00000014), rgba(0xffffff1a))
}
