//! Liquid Glass full-viewport modal dialog (`GlassDialog`) using HIG capsule footer layout.

use std::rc::Rc;

use nsh_base::dialog;
use nsh_core::prelude::*;

use crate::icons::{IconName, icon};
use crate::motion::{PRESS, animate_spring, animate_timing};
use crate::tokens;
use crate::ui::glass_layer::{
    GlassLayerController, GlassMaterial, GlassOptics, GlassUnderlayConfig, glass_underlay,
};

#[cfg(test)]
mod tests;

const DIALOG_MAX_WIDTH_PT: f32 = 448.0;
const ALERT_MAX_WIDTH_PT: f32 = 320.0;
const PANE_RADIUS_PT: f32 = 38.0;
const PANE_PAD_PT: f32 = 24.0;
const TRIGGER_PAD_PT: f32 = 16.0;
const DEFAULT_DIM: f32 = 0.30;

/// Button emphasis variant inside [`GlassDialog`] footers (matching Apple HIG alerts).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum DialogActionVariant {
    /// Soft translucent capsule in the pane's ink tone (`Cancel`).
    #[default]
    Quiet,
    /// Primary confirmation capsule in brand blue (`Save`).
    Solid,
    /// Destructive crimson label on a soft capsule (`Don't Save`).
    Destructive,
}

/// Action button placed inside the HIG capsule footer of [`GlassDialog`].
#[derive(Clone)]
#[non_exhaustive]
pub struct DialogAction {
    /// Button text label.
    pub label: SharedString,
    /// Visual emphasis (`Quiet`, `Solid`, or `Destructive`).
    pub variant: DialogActionVariant,
    /// Closes the dialog when pressed (`true` by default).
    pub close_on_press: bool,
    /// Callback invoked on press.
    pub on_press: Option<Rc<dyn Fn()>>,
}

impl DialogAction {
    /// Creates a quiet dialog footer button that closes the dialog on press.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: DialogActionVariant::Quiet,
            close_on_press: true,
            on_press: None,
        }
    }

    /// Sets the visual variant (`Quiet`, `Solid`, or `Destructive`).
    pub fn variant(mut self, variant: DialogActionVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Controls whether pressing this action closes the dialog (`true` by default).
    pub fn close_on_press(mut self, close: bool) -> Self {
        self.close_on_press = close;
        self
    }

    /// Attaches a press handler.
    pub fn on_press(mut self, f: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(f));
        self
    }
}

type ReactiveLabel = Rc<dyn Fn() -> SharedString>;
type DialogBodyBuilder = Rc<dyn Fn(Rc<dyn Fn()>) -> AnyElement>;
type DialogPortalBuilder = Rc<dyn Fn() -> AnyElement>;

#[derive(Clone)]
struct DialogPortalEntry {
    id: u64,
    open: Signal<bool>,
    render: DialogPortalBuilder,
}

/// Top-level modal portal host so [`GlassDialog`] mounts at the page root unclipped by ancestor tiles.
#[derive(Clone, Copy)]
pub struct GlassDialogHost {
    entries: Stored<Vec<DialogPortalEntry>>,
    next_id: Stored<u64>,
    revision: Signal<u64>,
}

impl GlassDialogHost {
    /// Creates an empty top-level modal host bound to the current reactive owner.
    pub fn new() -> Self {
        Self {
            entries: stored(Vec::new()),
            next_id: stored(1),
            revision: signal(0),
        }
    }

    fn register(&self, open: Signal<bool>, render: DialogPortalBuilder) -> u64 {
        let id = self.next_id.with(|n| {
            let cur = *n;
            *n = cur.wrapping_add(1);
            cur
        });
        self.entries.with(|list| {
            list.push(DialogPortalEntry { id, open, render });
        });
        self.revision.update(|r| *r = r.wrapping_add(1));
        id
    }

    fn unregister(&self, id: u64) {
        self.entries.with(|list| {
            list.retain(|entry| entry.id != id);
        });
        self.revision.update(|r| *r = r.wrapping_add(1));
    }
}

impl Default for GlassDialogHost {
    fn default() -> Self {
        Self::new()
    }
}

/// Renders all open [`GlassDialog`] portals registered with `host` at the root layer.
pub fn glass_dialog_outlet(host: GlassDialogHost) -> AnyElement {
    let ids = computed(move || {
        let _ = host.revision.get();
        host.entries.with(|list| {
            list.iter()
                .filter(|entry| entry.open.get())
                .map(|entry| entry.id)
                .collect::<Vec<_>>()
        })
    });
    each(
        move || ids.get(),
        |id: &u64| *id,
        move |id_sig, _| {
            let id = id_sig.get_untracked();
            let builder = host.entries.with(|list| {
                list.iter()
                    .find(|entry| entry.id == id)
                    .map(|entry| Rc::clone(&entry.render))
            });
            match builder {
                Some(render) => render(),
                None => view().into_element(),
            }
        },
    )
    .into_element()
}

enum DialogTrigger {
    None,
    Pill {
        label: ReactiveLabel,
        icon_name: Option<IconName>,
    },
    Custom(Box<AnyElement>),
}

/// Liquid Glass centered modal dialog (`glass-dialog.tsx`) using full-viewport flex centering.
pub struct GlassDialog {
    open: Option<Signal<bool>>,
    default_open: bool,
    alert: bool,
    dim: f32,
    trigger: DialogTrigger,
    icon: Option<IconName>,
    title: Option<SharedString>,
    description: Option<SharedString>,
    body: Option<DialogBodyBuilder>,
    actions: Vec<DialogAction>,
    test_id: Option<SharedString>,
    on_open_change: Option<Rc<dyn Fn(bool)>>,
}

impl GlassDialog {
    /// Creates an empty [`GlassDialog`] builder.
    pub fn new() -> Self {
        Self {
            open: None,
            default_open: false,
            alert: false,
            dim: DEFAULT_DIM,
            trigger: DialogTrigger::None,
            icon: None,
            title: None,
            description: None,
            body: None,
            actions: Vec::new(),
            test_id: None,
            on_open_change: None,
        }
    }

    /// Binds a controlled open [`Signal`].
    pub fn open(mut self, open: Signal<bool>) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets the initial open state when uncontrolled.
    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    /// Switches to Alert Dialog mode (narrower `320pt` pane, backdrop click does not dismiss).
    pub fn alert(mut self, alert: bool) -> Self {
        self.alert = alert;
        self
    }

    /// Sets the backdrop dim opacity (`0.0..=1.0`, default `0.30`).
    pub fn dim(mut self, dim: f32) -> Self {
        self.dim = dim.clamp(0.0, 1.0);
        self
    }

    /// Adds a built-in Liquid Glass trigger pill with static text.
    pub fn trigger_label(mut self, label: impl Into<SharedString>) -> Self {
        let text_val = label.into();
        let existing_icon = match &self.trigger {
            DialogTrigger::Pill { icon_name, .. } => *icon_name,
            DialogTrigger::None | DialogTrigger::Custom(_) => None,
        };
        self.trigger = DialogTrigger::Pill {
            label: Rc::new(move || text_val.clone()),
            icon_name: existing_icon,
        };
        self
    }

    /// Adds a built-in Liquid Glass trigger pill whose label updates reactively.
    pub fn trigger_reactive_label(mut self, label_fn: impl Fn() -> SharedString + 'static) -> Self {
        let existing_icon = match &self.trigger {
            DialogTrigger::Pill { icon_name, .. } => *icon_name,
            DialogTrigger::None | DialogTrigger::Custom(_) => None,
        };
        self.trigger = DialogTrigger::Pill {
            label: Rc::new(label_fn),
            icon_name: existing_icon,
        };
        self
    }

    /// Sets a leading stroke icon on the built-in trigger pill.
    pub fn trigger_icon(mut self, icon_name: IconName) -> Self {
        match self.trigger {
            DialogTrigger::Pill { label, .. } => {
                self.trigger = DialogTrigger::Pill {
                    label,
                    icon_name: Some(icon_name),
                };
            }
            DialogTrigger::None | DialogTrigger::Custom(_) => {
                self.trigger = DialogTrigger::Pill {
                    label: Rc::new(|| "Open".into()),
                    icon_name: Some(icon_name),
                };
            }
        }
        self
    }

    /// Supplies a custom trigger element.
    pub fn trigger(mut self, element: impl IntoElement) -> Self {
        self.trigger = DialogTrigger::Custom(Box::new(element.into_element()));
        self
    }

    /// Displays a circular icon badge above the title (matching `GlassDialogIcon`).
    pub fn icon(mut self, icon_name: IconName) -> Self {
        self.icon = Some(icon_name);
        self
    }

    /// Sets the dialog title (`17pt` semibold).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the muted dialog description (`15pt`).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Supplies custom body content (such as an input field) receiving a `close` callback.
    pub fn body(mut self, builder: impl Fn(Rc<dyn Fn()>) -> AnyElement + 'static) -> Self {
        self.body = Some(Rc::new(builder));
        self
    }

    /// Sets the HIG capsule footer buttons (Cancel first, primary action last).
    pub fn actions(mut self, actions: Vec<DialogAction>) -> Self {
        self.actions = actions;
        self
    }

    /// Sets an explicit `test_id` on the trigger button for headless tests.
    pub fn test_id(mut self, id: impl Into<SharedString>) -> Self {
        self.test_id = Some(id.into());
        self
    }

    /// Registers a callback invoked whenever the dialog opens or closes.
    pub fn on_open_change(mut self, f: impl Fn(bool) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(f));
        self
    }
}

impl Default for GlassDialog {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience constructor for [`GlassDialog`].
pub fn glass_dialog() -> GlassDialog {
    GlassDialog::new()
}

fn render_trigger(
    trigger: DialogTrigger,
    trigger_ref: ElementRef,
    test_id: Option<SharedString>,
    open_fn: Rc<dyn Fn()>,
) -> Option<AnyElement> {
    match trigger {
        DialogTrigger::None => None,
        DialogTrigger::Custom(el) => {
            let mut host = view()
                .element_ref(&trigger_ref)
                .cursor_pointer()
                .role(AccessibilityRole::Button)
                .on_press(move || open_fn())
                .child(*el);
            if let Some(id) = test_id {
                host = host.test_id(&id);
            }
            Some(host.into_element())
        }
        DialogTrigger::Pill { label, icon_name } => {
            let ctrl = GlassLayerController::new(
                180.0,
                48.0,
                TRIGGER_PAD_PT,
                GlassOptics::CLEAR.frost_cover,
            );
            let ready = signal(false);
            let hovered = signal(false);
            let underlay = glass_underlay(
                ctrl,
                GlassUnderlayConfig {
                    material: GlassMaterial::Clear,
                    optics: GlassOptics::CLEAR,
                    pad: TRIGGER_PAD_PT,
                    render_scale: 1.0,
                },
                || tokens::stage_rgb(dark()),
                || tokens::surface_rgb(dark()),
                ready,
            );
            let mut content = view().flex_row().items_center().gap(px(8.0));
            if let Some(name) = icon_name {
                content = content.child(icon(name, 16.0).text_color(tokens::foreground));
            }
            content = content.child(
                text(move || label())
                    .text_size(px(15.0))
                    .line_height(px(20.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(tokens::foreground),
            );

            let mut pill = view()
                .element_ref(&trigger_ref)
                .relative()
                .flex_row()
                .items_center()
                .justify_center()
                .h(px(48.0))
                .px(px(22.0))
                .rounded(tokens::RADIUS_PILL)
                .cursor_pointer()
                .role(AccessibilityRole::Button)
                .border_1()
                .style_with(move |s| {
                    if ready.get() {
                        s.border_color(rgba(0x0000_0000)).bg(rgba(0x0000_0000))
                    } else {
                        s.border_color(tokens::border_strong())
                            .bg(tokens::surface().opacity(0.86))
                    }
                })
                .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
                .on_layout(move |bounds: &Bounds<Points>| ctrl.sync_layout(bounds))
                .on_mouse_enter(move |_: &MouseEvent| {
                    hovered.set(true);
                    ctrl.on_hover_enter();
                })
                .on_mouse_leave(move |_: &MouseEvent| {
                    hovered.set(false);
                    ctrl.on_hover_leave();
                })
                .on_mouse_move(move |event: &MouseEvent| ctrl.on_mouse_move(event.position))
                .on_press_down(move |event: &PressEvent| {
                    ctrl.on_press_down(event.position, true, dark());
                })
                .on_press_up(move |_: &PressEvent| ctrl.on_press_up(hovered.get_untracked()))
                .on_press(move || open_fn())
                .child(underlay)
                .child(content);

            if let Some(id) = test_id {
                pill = pill.test_id(&id);
            }
            Some(pill.into_element())
        }
    }
}

fn render_dialog_action(
    action: DialogAction,
    pane_ctrl: GlassLayerController,
    close: Rc<dyn Fn()>,
) -> AnyElement {
    let variant = action.variant;
    let close_on_press = action.close_on_press;
    let on_press = action.on_press;
    let ink = move || match variant {
        DialogActionVariant::Solid => AdaptiveColor::new(rgb(0xffffff), rgb(0xffffff)),
        DialogActionVariant::Quiet => tokens::foreground(),
        DialogActionVariant::Destructive => tokens::destructive(),
    };

    view()
        .flex_1()
        .h(px(48.0))
        .px(px(20.0))
        .rounded(tokens::RADIUS_PILL)
        .items_center()
        .justify_center()
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .style_with(move |s| match variant {
            DialogActionVariant::Solid => s.bg(tokens::brand()),
            DialogActionVariant::Quiet | DialogActionVariant::Destructive => {
                s.bg(tokens::foreground().opacity(0.08))
            }
        })
        .hover(move |s| match variant {
            DialogActionVariant::Solid => s.bg(move || tokens::brand().opacity(0.92)),
            DialogActionVariant::Quiet | DialogActionVariant::Destructive => {
                s.bg(move || tokens::foreground().opacity(0.14))
            }
        })
        .active(|s| s.opacity(0.88))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .on_press(move || {
            pane_ctrl.trigger_glow_pulse();
            if let Some(cb) = &on_press {
                cb();
            }
            if close_on_press {
                close();
            }
        })
        .child(
            text(action.label)
                .text_size(px(15.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(ink),
        )
        .into_element()
}

struct ModalSpec {
    alert: bool,
    dim: f32,
    icon: Option<IconName>,
    title: Option<SharedString>,
    description: Option<SharedString>,
    body: Option<DialogBodyBuilder>,
    actions: Rc<Vec<DialogAction>>,
}

fn build_pane_content(
    spec: &ModalSpec,
    pane_ctrl: GlassLayerController,
    close: &Rc<dyn Fn()>,
) -> Vec<AnyElement> {
    let mut children = Vec::new();
    if let Some(icon_name) = spec.icon {
        children.push(
            view()
                .w(px(48.0))
                .h(px(48.0))
                .rounded(tokens::RADIUS_PILL)
                .items_center()
                .justify_center()
                .bg(move || tokens::foreground().opacity(0.08))
                .child(icon(icon_name, 24.0).text_color(tokens::foreground))
                .into_element(),
        );
    }
    if let Some(title) = &spec.title {
        children.push(
            text(title.clone())
                .text_size(px(17.0))
                .line_height(px(22.0))
                .font_weight(FontWeight::SEMIBOLD)
                .role(AccessibilityRole::Header)
                .text_color(tokens::foreground)
                .into_element(),
        );
    }
    if let Some(desc) = &spec.description {
        children.push(
            text(desc.clone())
                .text_size(px(15.0))
                .line_height(px(20.0))
                .text_color(tokens::muted_foreground)
                .into_element(),
        );
    }
    if let Some(builder) = &spec.body {
        children.push(builder(Rc::clone(close)));
    }
    if !spec.actions.is_empty() {
        let stacked = spec.actions.len() > 2;
        let mut footer = view().gap(px(10.0)).pt(px(6.0));
        footer = if stacked {
            footer.flex_col_reverse()
        } else {
            footer.flex_row()
        };
        for act in spec.actions.iter() {
            footer = footer.child(render_dialog_action(
                act.clone(),
                pane_ctrl,
                Rc::clone(close),
            ));
        }
        children.push(footer.into_element());
    }
    children
}

fn build_modal_shell(
    spec: &ModalSpec,
    pane: View,
    backdrop_opacity: AnimatedValue,
    close: &Rc<dyn Fn()>,
) -> AnyElement {
    let dim = spec.dim;
    let alert = spec.alert;
    let close_bg = Rc::clone(close);
    let backdrop = view()
        .absolute()
        .inset_0()
        .test_id("glass-dialog-backdrop")
        .bind_opacity(&backdrop_opacity)
        .bg(move || rgb(0x000000).opacity(dim))
        .on_press(move || {
            if !alert {
                close_bg();
            }
        });

    let role = if spec.alert {
        AccessibilityRole::AlertDialog
    } else {
        AccessibilityRole::Dialog
    };
    let close_cancel = Rc::clone(close);
    let mut modal = dialog()
        .presentation(ModalPresentation::FullScreen)
        .animation(ModalAnimation::Fade)
        .role(role)
        .close_on_escape(true)
        .close_on_backdrop_press(!spec.alert)
        .on_cancel(move || close_cancel())
        .flex_1()
        .child(
            view().flex_1().relative().child(backdrop).child(
                view()
                    .absolute()
                    .inset_0()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .p_4()
                    .pointer_events(PointerEvents::BoxNone)
                    .child(pane),
            ),
        );

    if let Some(title) = &spec.title {
        modal = modal.label(title.clone());
    }
    modal.into_element()
}

fn render_modal_pane(spec: &ModalSpec, close: &Rc<dyn Fn()>) -> AnyElement {
    let max_w = if spec.alert {
        ALERT_MAX_WIDTH_PT
    } else {
        DIALOG_MAX_WIDTH_PT
    };
    let pane_ctrl =
        GlassLayerController::new(max_w, 240.0, PANE_PAD_PT, GlassOptics::CARD.frost_cover);
    let pane_ready = signal(false);
    let pane_scale = animated_value(0.92);
    let pane_y = animated_value(12.0);
    let pane_opacity = animated_value(0.0);
    let backdrop_opacity = animated_value(0.0);

    animate_spring(&pane_scale, 1.0, PRESS);
    animate_spring(&pane_y, 0.0, PRESS);
    animate_timing(&pane_opacity, 1.0, 200.0, Easing::EaseOut);
    animate_timing(&backdrop_opacity, 1.0, 200.0, Easing::EaseOut);

    let underlay = glass_underlay(
        pane_ctrl,
        GlassUnderlayConfig {
            material: GlassMaterial::Frosted,
            optics: GlassOptics {
                corner_radius: PANE_RADIUS_PT,
                ..GlassOptics::CARD
            },
            pad: PANE_PAD_PT,
            render_scale: 0.5,
        },
        || tokens::background_rgb(dark()),
        || tokens::surface_rgb(dark()),
        pane_ready,
    );

    let mut pane = view()
        .relative()
        .flex_col()
        .w_full()
        .max_w(px(max_w))
        .rounded(px(PANE_RADIUS_PT))
        .px(px(22.0))
        .pt(px(23.0))
        .pb(px(14.0))
        .gap(px(16.0))
        .border_1()
        .shadow_xl()
        .bind_scale(&pane_scale)
        .bind_translate_y(&pane_y)
        .bind_opacity(&pane_opacity)
        .style_with(move |s| {
            if pane_ready.get() {
                s.border_color(rgba(0x0000_0000)).bg(rgba(0x0000_0000))
            } else {
                s.border_color(tokens::border_strong())
                    .bg(tokens::surface().opacity(0.94))
            }
        })
        .on_layout(move |bounds: &Bounds<Points>| pane_ctrl.sync_layout(bounds))
        .child(underlay);

    for item in build_pane_content(spec, pane_ctrl, close) {
        pane = pane.child(item);
    }

    build_modal_shell(spec, pane, backdrop_opacity, close)
}

impl IntoElement for GlassDialog {
    fn into_element(self) -> AnyElement {
        let open = self.open.unwrap_or_else(|| signal(self.default_open));
        let trigger_ref = element_ref();
        let on_open_change = self.on_open_change;
        let on_open_for_open = on_open_change.as_ref().map(Rc::clone);
        let on_open_for_close = on_open_change;

        let open_fn: Rc<dyn Fn()> = Rc::new(move || {
            open.set(true);
            if let Some(cb) = &on_open_for_open {
                cb(true);
            }
        });
        let close_fn: Rc<dyn Fn()> = Rc::new(move || {
            if !open.get_untracked() {
                return;
            }
            open.set(false);
            trigger_ref.focus();
            if let Some(cb) = &on_open_for_close {
                cb(false);
            }
        });

        let trigger_el = render_trigger(self.trigger, trigger_ref, self.test_id, open_fn);
        let spec = Rc::new(ModalSpec {
            alert: self.alert,
            dim: self.dim,
            icon: self.icon,
            title: self.title,
            description: self.description,
            body: self.body,
            actions: Rc::new(self.actions),
        });

        let mut host = view();
        if let Some(tr) = trigger_el {
            host = host.child(tr);
        }
        if let Some(portal) = use_context::<GlassDialogHost>() {
            let spec_portal = Rc::clone(&spec);
            let close_portal = Rc::clone(&close_fn);
            let entry_id = portal.register(
                open,
                Rc::new(move || render_modal_pane(&spec_portal, &close_portal)),
            );
            cleanup(move || portal.unregister(entry_id));
            host.into_element()
        } else {
            let modal_slot = when(
                move || open.get(),
                move || render_modal_pane(&spec, &close_fn),
            );
            host.child(modal_slot).into_element()
        }
    }
}
