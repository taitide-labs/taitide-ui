//! Liquid Glass pill-to-card & tile accordion wrapping `nsh_base::accordion()`.

use std::rc::Rc;

use nsh_base::{accordion, accordion_header, accordion_item, accordion_panel, accordion_trigger};
use nsh_core::element::{LayoutCurve, LayoutTransition};
use nsh_core::keymap::When;
use nsh_core::prelude::*;

use crate::icons::{IconName, icon};
use crate::kernel::accordion::{
    AccordionEvent, AccordionKernel, AccordionRules, find_neighbor_key, toggle_open_keys,
};
use crate::motion::{GlassTempo, animate_timing, glass_tempo};
use crate::tokens::{background_rgb, foreground, muted_foreground, surface_rgb, text_body};
use crate::ui::glass_layer::{
    GlassLayerController, GlassMaterial, GlassOptics, GlassUnderlayConfig, glass_underlay,
};

#[cfg(test)]
mod tests;

type ChangeCallback = Rc<dyn Fn(Vec<SharedString>)>;

const PAD_PT: f32 = 24.0;
const PILL_HEIGHT_PT: f32 = 56.0;
const PILL_UNIT: f32 = PILL_HEIGHT_PT / 120.0;
const TILE_RADIUS_DU: f32 = 38.5;

const PILL_OPTICS: GlassOptics = GlassOptics {
    corner_radius: 60.0,
    frost_blur: 14.0,
    frost_mix: 0.89,
    frost_cover: 0.48,
    saturation: 1.5,
    refract: 12.0,
    rim: 0.42,
    inner: 0.06,
    top_refl: 0.16,
    caustic: 0.03,
    shadow: 0.10,
    shadow_soft: 24.0,
    shadow_offset: 10.0,
    shadow_flush: 1.0,
    mirror_line: 0.25,
    mirror_band: 0.20,
    border_width: 0.6,
    border_alpha: 0.20,
    ..GlassOptics::CARD
};

const TILE_OPTICS: GlassOptics = GlassOptics {
    corner_radius: TILE_RADIUS_DU,
    ..PILL_OPTICS
};

/// Visual layout variant for [`GlassAccordion`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum GlassAccordionVariant {
    /// Floating stack of pills that morph into full frosted cards with stepper controls (default).
    #[default]
    Pills,
    /// Stacked FAQ tiles that part vertically around the expanded item.
    Tiles,
}

/// Tempo override for [`GlassAccordion`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum GlassAccordionTempo {
    /// Showcase timing (`450ms` pill morph).
    #[default]
    Default,
    /// Rapid UI timing (`300ms` open / `250ms` close).
    Quick,
}

impl From<GlassAccordionTempo> for GlassTempo {
    fn from(value: GlassAccordionTempo) -> Self {
        match value {
            GlassAccordionTempo::Default => GlassTempo::Default,
            GlassAccordionTempo::Quick => GlassTempo::Quick,
        }
    }
}

/// One collapsible item inside [`GlassAccordion`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlassAccordionEntry {
    /// Unique identifier for this item in `value` / `default_value`.
    pub value: SharedString,
    /// Pill or header title.
    pub title: SharedString,
    /// Card or panel body text displayed when expanded.
    pub body: SharedString,
    /// Prevents this item from toggling.
    pub disabled: bool,
}

impl GlassAccordionEntry {
    /// Creates an enabled accordion entry.
    pub fn new(
        value: impl Into<SharedString>,
        title: impl Into<SharedString>,
        body: impl Into<SharedString>,
    ) -> Self {
        Self {
            value: value.into(),
            title: title.into(),
            body: body.into(),
            disabled: false,
        }
    }

    /// Marks this entry disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Builder for a frosted Liquid Glass accordion whose pills expand into full cards.
pub struct GlassAccordion {
    items: Vec<GlassAccordionEntry>,
    value: Option<Reactive<Vec<SharedString>>>,
    default_value: Vec<SharedString>,
    multiple: bool,
    collapsible: bool,
    disabled: Reactive<bool>,
    variant: GlassAccordionVariant,
    show_controls: bool,
    tempo: GlassAccordionTempo,
    on_change: Option<ChangeCallback>,
}

/// Creates a new [`GlassAccordion`] with the given `items`.
pub fn glass_accordion(items: impl Into<Vec<GlassAccordionEntry>>) -> GlassAccordion {
    GlassAccordion {
        items: items.into(),
        value: None,
        default_value: Vec::new(),
        multiple: false,
        collapsible: true,
        disabled: Reactive::Static(false),
        variant: GlassAccordionVariant::Pills,
        show_controls: true,
        tempo: GlassAccordionTempo::Default,
        on_change: None,
    }
}

impl GlassAccordion {
    /// Binds a controlled list of expanded item `value`s.
    pub fn value(mut self, value: impl IntoReactive<Vec<SharedString>>) -> Self {
        self.value = Some(value.into_reactive());
        self
    }

    /// Sets the initially expanded item `value`s when uncontrolled.
    pub fn default_value(mut self, values: impl Into<Vec<SharedString>>) -> Self {
        self.default_value = values.into();
        self
    }

    /// Allows multiple items to remain expanded simultaneously.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Allows closing the last expanded item (`true` by default).
    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// Disables toggling all items.
    pub fn disabled(mut self, disabled: impl IntoReactive<bool>) -> Self {
        self.disabled = disabled.into_reactive();
        self
    }

    /// Selects `Pills` (pill-to-card morph) or `Tiles` (stacked FAQ).
    pub fn variant(mut self, variant: GlassAccordionVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Shows floating Previous (`↑`), Next (`↓`), and Close (`×`) controls in `Pills` variant.
    pub fn show_controls(mut self, show: bool) -> Self {
        self.show_controls = show;
        self
    }

    /// Overrides global animation tempo (`Default` or `Quick`).
    pub fn tempo(mut self, tempo: GlassAccordionTempo) -> Self {
        self.tempo = tempo;
        self
    }

    /// Invoked whenever the set of expanded item values changes.
    pub fn on_change(mut self, f: impl Fn(Vec<SharedString>) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl IntoElement for GlassAccordion {
    fn into_element(self) -> AnyElement {
        render_accordion(self)
    }
}

fn render_accordion(cfg: GlassAccordion) -> AnyElement {
    let controlled = cfg.value;
    let is_controlled = controlled.is_some();
    let own = signal(cfg.default_value);
    let open_values =
        computed(move || controlled.as_ref().map_or_else(|| own.get(), Reactive::get));

    let quick = cfg.tempo == GlassAccordionTempo::Quick || glass_tempo() == GlassTempo::Quick;
    let stack_ref = element_ref();
    let focused_inside = signal(false);

    let disabled_set = cfg.disabled.clone();
    let collapsible = cfg.collapsible;
    let multiple = cfg.multiple;
    let on_change = cfg.on_change;
    let items: Rc<Vec<GlassAccordionEntry>> = Rc::new(cfg.items);
    let set_open: ChangeCallback = Rc::new(move |next: Vec<SharedString>| {
        if untracked(|| disabled_set.get()) || (!collapsible && next.is_empty()) {
            return;
        }
        if !reduce_motion() {
            let ms = if quick { 280.0 } else { 450.0 };
            stack_ref.animate_layout(LayoutTransition::new(
                LayoutCurve::bezier(0.645, 0.045, 0.355, 1.0),
                ms,
            ));
        }
        if !is_controlled {
            own.set(next.clone());
        }
        if let Some(cb) = &on_change {
            cb(next);
        }
    });

    let toggle_item: Rc<dyn Fn(&str)> = {
        let set_open = Rc::clone(&set_open);
        let disabled_toggle = cfg.disabled.clone();
        Rc::new(move |target: &str| {
            if untracked(|| disabled_toggle.get()) {
                return;
            }
            let current = open_values.get_untracked();
            let next = apply_accordion_toggle(&current, target, multiple, collapsible);
            if next != current {
                set_open(next);
            }
        })
    };

    setup_escape_handler(open_values, collapsible, Rc::clone(&set_open));

    let items_list = render_items(ItemsRenderCtx {
        items: Rc::clone(&items),
        open_values,
        variant: cfg.variant,
        quick,
        stack_ref,
        multiple,
        disabled: cfg.disabled,
        set_open: Rc::clone(&set_open),
        toggle_item,
    });

    if cfg.variant == GlassAccordionVariant::Tiles {
        return view()
            .w_full()
            .max_w(px(576.0))
            .on_focus(move || focused_inside.set(true))
            .on_blur(move || focused_inside.set(false))
            .child(items_list)
            .into_element();
    }

    render_pills_chrome(
        &items,
        open_values,
        cfg.show_controls,
        focused_inside,
        items_list,
        &set_open,
    )
}

fn setup_escape_handler(
    open_values: Memo<Vec<SharedString>>,
    collapsible: bool,
    set_open: ChangeCallback,
) {
    effect(move || {
        let has_open = !open_values.with(Vec::is_empty);
        if !has_open || !collapsible {
            return;
        }
        let set_open = Rc::clone(&set_open);
        on_key_with(
            "escape",
            KeyOptions {
                when: When::Always,
                repeat: false,
                for_focus: false,
                ..Default::default()
            },
            move |_| {
                let current: Vec<String> = open_values
                    .get_untracked()
                    .iter()
                    .map(|s| s.to_string())
                    .collect();
                let res = AccordionKernel::transition(
                    &current,
                    AccordionEvent::CollapseAll,
                    AccordionRules {
                        multiple: true,
                        collapsible,
                        disabled: false,
                    },
                );
                if res.changed {
                    set_open(res.open.into_iter().map(SharedString::from).collect());
                }
            },
        );
    });
}

fn render_pills_chrome(
    items: &Rc<Vec<GlassAccordionEntry>>,
    open_values: Memo<Vec<SharedString>>,
    show_controls: bool,
    focused_inside: Signal<bool>,
    items_list: AnyElement,
    set_open: &ChangeCallback,
) -> AnyElement {
    let has_open = computed(move || !open_values.with(Vec::is_empty));
    let (ctrl_opacity, ctrl_scale) = setup_chrome_anims(has_open);

    view()
        .relative()
        .w_full()
        .max_w(px(576.0))
        .min_h(px(360.0))
        .px(px(16.0))
        .flex_row()
        .items_center()
        .gap(px(20.0))
        .on_focus(move || focused_inside.set(true))
        .on_blur(move || focused_inside.set(false))
        .when(show_controls, |parent| {
            parent.child(build_step_controls(
                items,
                open_values,
                has_open,
                ctrl_opacity,
                ctrl_scale,
                set_open,
            ))
        })
        .child(view().flex_1().child(items_list))
        .when(show_controls, |parent| {
            parent.child(build_close_control(
                has_open,
                ctrl_opacity,
                ctrl_scale,
                set_open,
            ))
        })
        .into_element()
}

fn setup_chrome_anims(has_open: Memo<bool>) -> (AnimatedValue, AnimatedValue) {
    let initial_open = untracked(|| has_open.get());
    let ctrl_opacity = animated_value(if initial_open { 1.0 } else { 0.0 });
    let ctrl_scale = animated_value(if initial_open { 1.0 } else { 0.9 });

    effect(move || {
        let shown = has_open.get();
        let dur = if shown { 220.0 } else { 150.0 };
        animate_timing(
            &ctrl_opacity,
            if shown { 1.0 } else { 0.0 },
            dur,
            Easing::EaseOut,
        );
        animate_timing(
            &ctrl_scale,
            if shown { 1.0 } else { 0.9 },
            dur,
            Easing::EaseOut,
        );
    });

    (ctrl_opacity, ctrl_scale)
}

fn build_step_controls(
    items: &Rc<Vec<GlassAccordionEntry>>,
    open_values: Memo<Vec<SharedString>>,
    has_open: Memo<bool>,
    ctrl_opacity: AnimatedValue,
    ctrl_scale: AnimatedValue,
    set_open: &ChangeCallback,
) -> AnyElement {
    let items_prev = Rc::clone(items);
    let set_open_prev = Rc::clone(set_open);
    let step_prev = move || {
        if let Some(target) = neighbor_item(&items_prev, open_values, -1) {
            set_open_prev(vec![target]);
        }
    };

    let items_next = Rc::clone(items);
    let set_open_next = Rc::clone(set_open);
    let step_next = move || {
        if let Some(target) = neighbor_item(&items_next, open_values, 1) {
            set_open_next(vec![target]);
        }
    };

    let items_can_prev = Rc::clone(items);
    let items_can_next = Rc::clone(items);
    let can_prev = computed(move || neighbor_item(&items_can_prev, open_values, -1).is_some());
    let can_next = computed(move || neighbor_item(&items_can_next, open_values, 1).is_some());

    view()
        .flex_col()
        .gap(px(20.0))
        .bind_opacity(&ctrl_opacity)
        .bind_scale(&ctrl_scale)
        .style_with(move |s| {
            if has_open.get() {
                s
            } else {
                s.pointer_events(PointerEvents::None)
            }
        })
        .child(floating_control_button(
            IconName::ChevronUp,
            "Previous",
            has_open,
            can_prev,
            step_prev,
        ))
        .child(floating_control_button(
            IconName::ChevronDown,
            "Next",
            has_open,
            can_next,
            step_next,
        ))
        .into_element()
}

fn build_close_control(
    has_open: Memo<bool>,
    ctrl_opacity: AnimatedValue,
    ctrl_scale: AnimatedValue,
    set_open: &ChangeCallback,
) -> AnyElement {
    let set_open_close = Rc::clone(set_open);
    view()
        .absolute()
        .top(px(12.0))
        .right(px(12.0))
        .bind_opacity(&ctrl_opacity)
        .bind_scale(&ctrl_scale)
        .style_with(move |s| {
            if has_open.get() {
                s
            } else {
                s.pointer_events(PointerEvents::None)
            }
        })
        .child(floating_control_button(
            IconName::X,
            "Close",
            has_open,
            computed(|| true),
            move || set_open_close(Vec::new()),
        ))
        .into_element()
}

fn floating_control_button(
    icon_name: IconName,
    label: &'static str,
    shown: Memo<bool>,
    enabled: Memo<bool>,
    on_press: impl Fn() + 'static,
) -> AnyElement {
    let shader_ready = signal(false);
    let ctrl = GlassLayerController::new(36.0, 36.0, 16.0, 0.35);

    view()
        .relative()
        .w(px(36.0))
        .h(px(36.0))
        .rounded_full()
        .items_center()
        .justify_center()
        .role(AccessibilityRole::Button)
        .label(label)
        .disabled(computed(move || !shown.get() || !enabled.get()))
        .accessibility_elements_hidden(move || !shown.get())
        .cursor(Cursor::Pointer)
        .style_with(move |s| {
            let s = if enabled.get() { s } else { s.opacity(0.4) };
            if shader_ready.get() {
                s
            } else {
                s.bg(fallback_bg())
                    .border_1()
                    .border_color(fallback_border())
            }
        })
        .on_layout(move |bounds: &Bounds<Points>| ctrl.sync_layout(bounds))
        .on_mouse_enter(move |_: &MouseEvent| ctrl.on_hover_enter())
        .on_mouse_leave(move |_: &MouseEvent| ctrl.on_hover_leave())
        .on_press(move || {
            if shown.get_untracked() && enabled.get_untracked() {
                on_press();
            }
        })
        .child(glass_underlay(
            ctrl,
            GlassUnderlayConfig {
                material: GlassMaterial::Frosted,
                optics: GlassOptics::CLEAR,
                pad: 16.0,
                render_scale: 1.0,
            },
            move || surface_rgb(dark()),
            move || background_rgb(dark()),
            shader_ready,
        ))
        .child(icon(icon_name, 18.0).text_color(foreground))
        .into_element()
}

struct ItemsRenderCtx {
    items: Rc<Vec<GlassAccordionEntry>>,
    open_values: Memo<Vec<SharedString>>,
    variant: GlassAccordionVariant,
    quick: bool,
    stack_ref: ElementRef,
    multiple: bool,
    disabled: Reactive<bool>,
    set_open: ChangeCallback,
    toggle_item: Rc<dyn Fn(&str)>,
}

fn render_items(ctx: ItemsRenderCtx) -> AnyElement {
    let ItemsRenderCtx {
        items,
        open_values,
        variant,
        quick,
        stack_ref,
        multiple,
        disabled,
        set_open,
        toggle_item,
    } = ctx;
    let gap = match variant {
        GlassAccordionVariant::Pills => px(12.0),
        GlassAccordionVariant::Tiles => px(4.0),
    };

    accordion()
        .value(open_values)
        .multiple(multiple)
        .disabled(disabled)
        .on_change(move |next: &Vec<SharedString>| set_open(next.clone()))
        .child(
            view()
                .element_ref(&stack_ref)
                .w_full()
                .flex_col()
                .items_start()
                .gap(gap)
                .child(each(
                    move || (*items).clone(),
                    |entry: &GlassAccordionEntry| entry.value.clone(),
                    move |entry_sig, _| {
                        let entry = entry_sig.get_untracked();
                        match variant {
                            GlassAccordionVariant::Pills => {
                                render_pill_item(entry, open_values, quick, Rc::clone(&toggle_item))
                            }
                            GlassAccordionVariant::Tiles => {
                                render_tile_item(entry, open_values, quick)
                            }
                        }
                    },
                )),
        )
        .into_element()
}

fn render_pill_item(
    entry: GlassAccordionEntry,
    open_values: Memo<Vec<SharedString>>,
    quick: bool,
    toggle_item: Rc<dyn Fn(&str)>,
) -> AnyElement {
    let val = entry.value.clone();
    let toggle_val = entry.value.clone();
    let is_open = computed(move || open_values.with(|list| list.contains(&val)));
    let shader_ready = signal(false);
    let ctrl = GlassLayerController::new(140.0, PILL_HEIGHT_PT, PAD_PT, PILL_OPTICS.frost_cover);

    let trigger_title = entry.title.clone();
    let card_title = entry.title.clone();
    let item_disabled = entry.disabled;
    let spring = if quick {
        Spring::from_stiffness(545.0).damping_ratio(0.95)
    } else {
        Spring::from_stiffness(300.0).damping_ratio(0.95)
    };

    accordion_item()
        .value(entry.value)
        .disabled(item_disabled)
        .relative()
        .rounded(px(28.0))
        .style_with(move |s| {
            let s = if is_open.get() {
                s.w_full().max_w(px(400.0))
            } else {
                s
            };
            if shader_ready.get() {
                s
            } else {
                s.bg(fallback_bg())
                    .border_1()
                    .border_color(fallback_border())
            }
        })
        .on_layout(move |bounds: &Bounds<Points>| {
            let w = bounds.size.width.0.max(1.0);
            let h = bounds.size.height.0.max(1.0);
            ctrl.cx.set(PAD_PT + w * 0.5);
            ctrl.cy.set(PAD_PT + h * 0.5);
            ctrl.hx.set(w * 0.5);
            ctrl.hy.set(h * 0.5);
            ctrl.unit.set(PILL_UNIT);
        })
        .child(glass_underlay(
            ctrl,
            GlassUnderlayConfig {
                material: GlassMaterial::Frosted,
                optics: PILL_OPTICS,
                pad: PAD_PT,
                render_scale: 0.5,
            },
            move || surface_rgb(dark()),
            move || background_rgb(dark()),
            shader_ready,
        ))
        .child(when(
            move || !is_open.get(),
            move || {
                accordion_header().child(
                    accordion_trigger()
                        .accessibility_label(trigger_title.clone())
                        .h(px(PILL_HEIGHT_PT))
                        .pl(px(14.0))
                        .pr(px(32.0))
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .cursor(Cursor::Pointer)
                        .child(icon(IconName::Plus, 20.0).text_color(foreground))
                        .child(
                            text(trigger_title.clone())
                                .text_size(px(16.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(foreground),
                        ),
                )
            },
        ))
        .child(
            accordion_panel()
                .reveal(true)
                .reveal_spring(spring)
                .accessibility_label(entry.title.clone())
                .child(
                    view()
                        .p(px(28.0))
                        .flex_col()
                        .gap_3()
                        .child(render_expanded_pill_header(
                            card_title,
                            toggle_val,
                            item_disabled,
                            is_open,
                            toggle_item,
                        ))
                        .child(text(entry.body).map(text_body).text_color(foreground)),
                ),
        )
        .into_element()
}

fn render_expanded_pill_header(
    card_title: SharedString,
    toggle_val: SharedString,
    item_disabled: bool,
    is_open: Memo<bool>,
    toggle_item: Rc<dyn Fn(&str)>,
) -> View {
    view()
        .w_full()
        .flex_row()
        .items_center()
        .cursor(Cursor::Pointer)
        .role(AccessibilityRole::Button)
        .label(card_title.clone())
        .disabled(item_disabled)
        .accessibility_state(move || AccessibilityState {
            expanded: Some(is_open.get()),
            disabled: item_disabled,
            ..AccessibilityState::default()
        })
        .on_press(move || {
            if !item_disabled {
                toggle_item(toggle_val.as_ref());
            }
        })
        .child(
            text(card_title)
                .map(text_body)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(foreground),
        )
}

fn render_tile_item(
    entry: GlassAccordionEntry,
    open_values: Memo<Vec<SharedString>>,
    quick: bool,
) -> AnyElement {
    let val = entry.value.clone();
    let is_open = computed(move || open_values.with(|list| list.contains(&val)));
    let shader_ready = signal(false);
    let ctrl = GlassLayerController::new(360.0, PILL_HEIGHT_PT, PAD_PT, TILE_OPTICS.frost_cover);

    let spring = if quick {
        Spring::from_stiffness(545.0).damping_ratio(0.75)
    } else {
        Spring::from_stiffness(300.0).damping_ratio(0.58)
    };

    accordion_item()
        .value(entry.value)
        .disabled(entry.disabled)
        .relative()
        .w_full()
        .px(px(24.0))
        .rounded(px(18.0))
        .style_with(move |s| {
            let s = if is_open.get() { s.my(px(10.0)) } else { s };
            if shader_ready.get() {
                s
            } else {
                s.bg(fallback_bg())
                    .border_1()
                    .border_color(fallback_border())
            }
        })
        .on_layout(move |bounds: &Bounds<Points>| {
            let w = bounds.size.width.0.max(1.0);
            let h = bounds.size.height.0.max(1.0);
            ctrl.cx.set(PAD_PT + w * 0.5);
            ctrl.cy.set(PAD_PT + h * 0.5);
            ctrl.hx.set(w * 0.5);
            ctrl.hy.set(h * 0.5);
            ctrl.unit.set(PILL_UNIT);
        })
        .child(glass_underlay(
            ctrl,
            GlassUnderlayConfig {
                material: GlassMaterial::Frosted,
                optics: TILE_OPTICS,
                pad: PAD_PT,
                render_scale: 0.5,
            },
            move || surface_rgb(dark()),
            move || background_rgb(dark()),
            shader_ready,
        ))
        .child(
            accordion_header().child(
                accordion_trigger()
                    .accessibility_label(entry.title.clone())
                    .w_full()
                    .py(px(14.0))
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .cursor(Cursor::Pointer)
                    .child(
                        text(entry.title.clone())
                            .text_size(px(16.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(foreground),
                    )
                    .child(
                        icon(
                            if is_open.get_untracked() {
                                IconName::ChevronUp
                            } else {
                                IconName::ChevronDown
                            },
                            16.0,
                        )
                        .text_color(muted_foreground),
                    ),
            ),
        )
        .child(
            accordion_panel()
                .reveal(true)
                .reveal_spring(spring)
                .accessibility_label(entry.title)
                .child(
                    view()
                        .pb(px(14.0))
                        .child(text(entry.body).map(text_body).text_color(muted_foreground)),
                ),
        )
        .into_element()
}

/// Computes the next expanded item list when toggling `target` under `multiple` and `collapsible` rules.
pub fn apply_accordion_toggle(
    current: &[SharedString],
    target: &str,
    multiple: bool,
    collapsible: bool,
) -> Vec<SharedString> {
    let cur: Vec<String> = current.iter().map(|s| s.to_string()).collect();
    toggle_open_keys(&cur, target, multiple, collapsible)
        .into_iter()
        .map(SharedString::from)
        .collect()
}

fn neighbor_item(
    entries: &[GlassAccordionEntry],
    open_values: Memo<Vec<SharedString>>,
    offset: isize,
) -> Option<SharedString> {
    let items: Vec<(String, bool)> = entries
        .iter()
        .map(|entry| (entry.value.to_string(), entry.disabled))
        .collect();
    let open: Vec<String> = open_values.with(|list| list.iter().map(|v| v.to_string()).collect());
    find_neighbor_key(&items, &open, offset).map(SharedString::from)
}

fn fallback_bg() -> AdaptiveColor {
    AdaptiveColor::new(rgba(0xffffff99), rgba(0x00000099))
}

fn fallback_border() -> AdaptiveColor {
    AdaptiveColor::new(rgba(0x00000014), rgba(0xffffff1a))
}
