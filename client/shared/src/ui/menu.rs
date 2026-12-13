//! Liquid Glass full menu (`GlassMenu`) with icons, shortcuts, groups, checkboxes, and nested submenus.

use std::rc::Rc;

use nsh_base::{
    MenuEvent, MenuPresentation, OpenChangeReason, SubmenuEvent, menu, menu_item, menu_separator,
    submenu,
};
use nsh_core::prelude::*;

use crate::icons::{IconName, icon};
use crate::tokens;
use crate::ui::glass_layer::{
    GlassLayerController, GlassMaterial, GlassOptics, GlassUnderlayConfig, glass_underlay,
};
use crate::ui::popup::{
    GlassPopupController, GlassPopupTriggerConfig, PopupMode, glass_popup_trigger_shell,
};

#[cfg(test)]
mod tests;

const TRIGGER_HEIGHT_PT: f32 = 48.0;
const MENU_MIN_WIDTH_PT: f32 = 200.0;
const SUBMENU_MIN_WIDTH_PT: f32 = 176.0;
const PANEL_PAD_PT: f32 = 28.0;

type ActionCallback = Rc<dyn Fn()>;
type CheckedCallback = Rc<dyn Fn(bool)>;

/// Actionable item inside [`GlassMenu`].
#[derive(Clone)]
#[non_exhaustive]
pub struct GlassMenuItem {
    /// Visible label text.
    pub label: SharedString,
    /// Optional leading stroke icon.
    pub icon: Option<IconName>,
    /// Optional trailing keyboard shortcut hint (e.g. `"⌘S"`).
    pub shortcut: Option<SharedString>,
    /// Renders in destructive crimson styling.
    pub destructive: bool,
    /// Disables activation and dims the item.
    pub disabled: bool,
    /// Closes the menu after activation (`true` by default).
    pub close_on_select: bool,
    /// Callback invoked on selection.
    pub on_select: Option<ActionCallback>,
}

impl GlassMenuItem {
    /// Creates an enabled menu action item.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            shortcut: None,
            destructive: false,
            disabled: false,
            close_on_select: true,
            on_select: None,
        }
    }

    /// Sets a leading stroke icon.
    pub fn icon(mut self, icon_name: IconName) -> Self {
        self.icon = Some(icon_name);
        self
    }

    /// Sets a trailing shortcut string.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Marks the item as destructive.
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// Marks the item as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Controls whether selecting this item closes the menu (`true` by default).
    pub fn close_on_select(mut self, close: bool) -> Self {
        self.close_on_select = close;
        self
    }

    /// Attaches a selection handler.
    pub fn on_select(mut self, f: impl Fn() + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

/// Checkable toggle item inside [`GlassMenu`].
#[derive(Clone)]
#[non_exhaustive]
pub struct GlassMenuCheckboxItem {
    /// Visible label text.
    pub label: SharedString,
    /// Optional leading stroke icon.
    pub icon: Option<IconName>,
    /// Reactive checked state signal.
    pub checked: Signal<bool>,
    /// Disables toggling when `true`.
    pub disabled: bool,
    /// Closes the menu on toggle (`false` by default).
    pub close_on_select: bool,
    /// Optional callback invoked with the new checked value.
    pub on_change: Option<CheckedCallback>,
}

impl GlassMenuCheckboxItem {
    /// Creates a checkbox menu item bound to `checked`.
    pub fn new(label: impl Into<SharedString>, checked: Signal<bool>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            checked,
            disabled: false,
            close_on_select: false,
            on_change: None,
        }
    }

    /// Sets a leading stroke icon.
    pub fn icon(mut self, icon_name: IconName) -> Self {
        self.icon = Some(icon_name);
        self
    }

    /// Marks the checkbox item disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Controls whether toggling closes the menu (`false` by default).
    pub fn close_on_select(mut self, close: bool) -> Self {
        self.close_on_select = close;
        self
    }

    /// Registers a change handler receiving the new boolean value.
    pub fn on_change(mut self, f: impl Fn(bool) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

/// Nested submenu entry inside [`GlassMenu`].
#[derive(Clone)]
#[non_exhaustive]
pub struct GlassMenuSubmenu {
    /// Label shown on the submenu trigger row (e.g. `"Move to"`).
    pub label: SharedString,
    /// Optional leading icon on the submenu trigger row.
    pub icon: Option<IconName>,
    /// Disables opening the submenu when `true`.
    pub disabled: bool,
    /// Child entries displayed inside the cascading submenu surface.
    pub items: Vec<GlassMenuEntry>,
}

impl GlassMenuSubmenu {
    /// Creates a submenu triggered by `label` with nested `items`.
    pub fn new(label: impl Into<SharedString>, items: Vec<GlassMenuEntry>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            disabled: false,
            items,
        }
    }

    /// Sets a leading icon on the submenu trigger row.
    pub fn icon(mut self, icon_name: IconName) -> Self {
        self.icon = Some(icon_name);
        self
    }

    /// Marks the submenu trigger disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Entry inside a [`GlassMenu`] or nested [`GlassMenuSubmenu`].
#[derive(Clone)]
#[non_exhaustive]
pub enum GlassMenuEntry {
    /// Clickable action row.
    Item(GlassMenuItem),
    /// Toggleable checkbox row.
    Checkbox(GlassMenuCheckboxItem),
    /// Quiet group section header label.
    GroupLabel(SharedString),
    /// Hairline horizontal separator.
    Separator,
    /// Cascading submenu opening on hover, press, or right arrow.
    Submenu(GlassMenuSubmenu),
}

enum TriggerKind {
    RoundIcon {
        icon_name: IconName,
        a11y_label: SharedString,
    },
    Pill {
        label: SharedString,
        icon_name: Option<IconName>,
    },
    Custom(Box<AnyElement>),
}

/// Liquid Glass menu (`glass-menu.tsx`) built on `nsh_base::menu` and `nsh_base::submenu`.
pub struct GlassMenu {
    trigger: TriggerKind,
    entries: Vec<GlassMenuEntry>,
    open: Option<Signal<bool>>,
    default_open: bool,
    presentation: MenuPresentation,
    placement: Placement,
    align: Align,
    offset: Points,
    min_width: f32,
    test_id: Option<SharedString>,
    on_open_change: Option<Rc<dyn Fn(bool)>>,
}

impl GlassMenu {
    /// Creates a menu triggered by a labeled glass pill button.
    pub fn new(trigger_label: impl Into<SharedString>, entries: Vec<GlassMenuEntry>) -> Self {
        Self {
            trigger: TriggerKind::Pill {
                label: trigger_label.into(),
                icon_name: None,
            },
            entries,
            open: None,
            default_open: false,
            presentation: MenuPresentation::Popover,
            placement: Placement::Bottom,
            align: Align::Center,
            offset: px(8.0),
            min_width: MENU_MIN_WIDTH_PT,
            test_id: None,
            on_open_change: None,
        }
    }

    /// Creates a menu growing from a circular icon trigger (e.g. `IconName::MoreHorizontal`).
    pub fn icon(
        icon_name: IconName,
        accessibility_label: impl Into<SharedString>,
        entries: Vec<GlassMenuEntry>,
    ) -> Self {
        Self {
            trigger: TriggerKind::RoundIcon {
                icon_name,
                a11y_label: accessibility_label.into(),
            },
            entries,
            open: None,
            default_open: false,
            presentation: MenuPresentation::Popover,
            placement: Placement::Bottom,
            align: Align::Center,
            offset: px(8.0),
            min_width: MENU_MIN_WIDTH_PT,
            test_id: None,
            on_open_change: None,
        }
    }

    /// Replaces the trigger with a custom element (such as a button-group segment).
    pub fn trigger(mut self, element: impl IntoElement) -> Self {
        self.trigger = TriggerKind::Custom(Box::new(element.into_element()));
        self
    }

    /// Adds a leading icon to a pill trigger.
    pub fn trigger_icon(mut self, icon_name: IconName) -> Self {
        if let TriggerKind::Pill { label, .. } = self.trigger {
            self.trigger = TriggerKind::Pill {
                label,
                icon_name: Some(icon_name),
            };
        }
        self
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

    /// Overrides the menu presentation mode (`MenuPresentation::Popover` by default).
    pub fn presentation(mut self, presentation: MenuPresentation) -> Self {
        self.presentation = presentation;
        self
    }

    /// Sets preferred anchor placement (`Placement::Bottom` by default).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets alignment along the anchor edge (`Align::Center` by default).
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Sets gap between trigger and menu panel (`8pt` by default).
    pub fn offset(mut self, offset: Points) -> Self {
        self.offset = offset;
        self
    }

    /// Sets minimum width of the root menu panel (`200pt` by default).
    pub fn min_width(mut self, min_width: f32) -> Self {
        self.min_width = min_width;
        self
    }

    /// Sets an explicit `test_id` on the trigger for headless tests.
    pub fn test_id(mut self, id: impl Into<SharedString>) -> Self {
        self.test_id = Some(id.into());
        self
    }

    /// Registers a callback invoked when the menu opens or closes.
    pub fn on_open_change(mut self, f: impl Fn(bool) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(f));
        self
    }
}

/// Convenience constructor for a round icon-triggered [`GlassMenu`].
pub fn glass_menu_icon(
    icon_name: IconName,
    accessibility_label: impl Into<SharedString>,
    entries: Vec<GlassMenuEntry>,
) -> GlassMenu {
    GlassMenu::icon(icon_name, accessibility_label, entries)
}

/// Convenience constructor for a labeled pill [`GlassMenu`].
pub fn glass_menu(
    trigger_label: impl Into<SharedString>,
    entries: Vec<GlassMenuEntry>,
) -> GlassMenu {
    GlassMenu::new(trigger_label, entries)
}

fn render_action_item(item: GlassMenuItem, ctrl: GlassPopupController) -> AnyElement {
    let destructive = item.destructive;
    let disabled = item.disabled;
    let on_select = item.on_select;
    let ink = move || {
        if destructive {
            tokens::destructive()
        } else {
            tokens::foreground()
        }
    };

    let mut content = view().flex_1().flex_row().items_center().gap(px(10.0));
    if let Some(icon_name) = item.icon {
        content = content.child(icon(icon_name, 16.0).text_color(ink));
    }
    content = content.child(
        text(item.label)
            .flex_1()
            .text_size(px(15.0))
            .line_height(px(20.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink),
    );
    if let Some(shortcut) = item.shortcut {
        content = content.child(
            tokens::text_ui(text(shortcut))
                .pl(px(16.0))
                .opacity(0.55)
                .text_color(tokens::muted_foreground),
        );
    }

    menu_item()
        .disabled(disabled)
        .destructive(destructive)
        .close_on_select(item.close_on_select)
        .h(px(40.0))
        .px(px(14.0))
        .rounded(px(16.0))
        .flex_row()
        .items_center()
        .cursor_pointer()
        .style_when(move || disabled, |s| s.opacity(0.4))
        .hover(move |s| {
            if destructive {
                s.bg(move || tokens::destructive().opacity(0.12))
            } else {
                s.bg(tokens::accent)
            }
        })
        .focus(|s| s.bg(tokens::accent))
        .on_select(move || {
            ctrl.on_item_select();
            if let Some(cb) = &on_select {
                cb();
            }
        })
        .child(content)
        .into_element()
}

fn render_checkbox_item(item: GlassMenuCheckboxItem, ctrl: GlassPopupController) -> AnyElement {
    let checked = item.checked;
    let disabled = item.disabled;
    let on_change = item.on_change;

    let mut row = view().flex_1().flex_row().items_center().gap(px(10.0));
    if let Some(icon_name) = item.icon {
        row = row.child(icon(icon_name, 16.0).text_color(tokens::foreground));
    }
    row = row
        .child(
            text(item.label)
                .flex_1()
                .text_size(px(15.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(tokens::foreground),
        )
        .child(
            view()
                .w(px(18.0))
                .h(px(18.0))
                .items_center()
                .justify_center()
                .child(when(
                    move || checked.get(),
                    move || icon(IconName::Check, 15.0).text_color(tokens::foreground),
                )),
        );

    menu_item()
        .checked(move || Some(checked.get()))
        .disabled(disabled)
        .close_on_select(item.close_on_select)
        .h(px(40.0))
        .px(px(14.0))
        .rounded(px(16.0))
        .flex_row()
        .items_center()
        .cursor_pointer()
        .style_when(move || disabled, |s| s.opacity(0.4))
        .hover(|s| s.bg(tokens::accent))
        .focus(|s| s.bg(tokens::accent))
        .on_select(move || {
            ctrl.on_item_select();
            let next = !checked.get_untracked();
            checked.set(next);
            if let Some(cb) = &on_change {
                cb(next);
            }
        })
        .child(row)
        .into_element()
}

fn render_submenu_entry(
    sub: GlassMenuSubmenu,
    ctrl: GlassPopupController,
    close_root: Rc<dyn Fn()>,
) -> AnyElement {
    let disabled = sub.disabled;
    let label = sub.label;
    let mut trigger_row = view()
        .flex_row()
        .items_center()
        .gap(px(10.0))
        .h(px(40.0))
        .px(px(14.0))
        .rounded(px(16.0))
        .cursor_pointer()
        .style_when(move || disabled, |s| s.opacity(0.4))
        .hover(|s| s.bg(tokens::accent))
        .focus(|s| s.bg(tokens::accent));

    if let Some(icon_name) = sub.icon {
        trigger_row = trigger_row.child(icon(icon_name, 16.0).text_color(tokens::foreground));
    }
    trigger_row = trigger_row
        .child(
            text(label.clone())
                .flex_1()
                .text_size(px(15.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(tokens::foreground),
        )
        .child(
            icon(IconName::ChevronRight, 15.0)
                .opacity(0.55)
                .text_color(tokens::foreground),
        );

    let back_row = view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .h(px(40.0))
        .px(px(14.0))
        .rounded(px(16.0))
        .hover(|s| s.bg(tokens::accent))
        .child(icon(IconName::ArrowLeft, 15.0).text_color(tokens::foreground))
        .child(
            text(label)
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tokens::foreground),
        );

    let items = Rc::new(sub.items);
    let close_for_cancel = Rc::clone(&close_root);
    let close_for_child = close_root;
    submenu()
        .disabled(disabled)
        .offset(px(10.0 - PANEL_PAD_PT))
        .on_open_change(move |ev: &SubmenuEvent| {
            if let SubmenuEvent::OpenChange(false, OpenChangeReason::Cancel) = ev {
                close_for_cancel();
            }
        })
        .trigger(trigger_row)
        .back(back_row)
        .child(dynamic(move || {
            render_entries_surface(&items, ctrl, SUBMENU_MIN_WIDTH_PT, &close_for_child)
        }))
        .into_element()
}

fn render_entries_surface(
    entries: &[GlassMenuEntry],
    ctrl: GlassPopupController,
    min_width: f32,
    close_root: &Rc<dyn Fn()>,
) -> AnyElement {
    let sub_ctrl = GlassLayerController::new(
        min_width,
        160.0,
        PANEL_PAD_PT,
        GlassOptics::POPUP.frost_cover,
    );
    let sub_ready = signal(false);
    let underlay = glass_underlay(
        sub_ctrl,
        GlassUnderlayConfig {
            material: GlassMaterial::Frosted,
            optics: GlassOptics::POPUP,
            pad: PANEL_PAD_PT,
            render_scale: 0.75,
        },
        || tokens::stage_rgb(dark()),
        || tokens::surface_rgb(dark()),
        sub_ready,
    );

    let mut list = view()
        .relative()
        .flex_col()
        .gap(px(2.0))
        .min_w(px(min_width))
        .p(px(6.0))
        .rounded(px(24.0))
        .border_1()
        .style_with(move |s| {
            if sub_ready.get() {
                s.border_color(rgba(0x0000_0000)).bg(rgba(0x0000_0000))
            } else {
                s.border_color(tokens::border_strong())
                    .bg(tokens::surface().opacity(0.92))
                    .shadow_xl()
            }
        })
        .on_layout(move |bounds: &Bounds<Points>| sub_ctrl.sync_layout(bounds))
        .child(underlay);

    for entry in entries.iter() {
        let el = match entry {
            GlassMenuEntry::Item(item) => render_action_item(item.clone(), ctrl),
            GlassMenuEntry::Checkbox(cb) => render_checkbox_item(cb.clone(), ctrl),
            GlassMenuEntry::GroupLabel(heading) => tokens::text_caption(text(heading.clone()))
                .px(px(14.0))
                .pt(px(8.0))
                .pb(px(4.0))
                .font_weight(FontWeight::MEDIUM)
                .opacity(0.6)
                .text_color(tokens::muted_foreground)
                .into_element(),
            GlassMenuEntry::Separator => menu_separator()
                .h(px(1.0))
                .mx(px(14.0))
                .my(px(4.0))
                .bg(tokens::border)
                .into_element(),
            GlassMenuEntry::Submenu(sub) => {
                render_submenu_entry(sub.clone(), ctrl, Rc::clone(close_root))
            }
        };
        list = list.child(el);
    }
    view()
        .p(px(PANEL_PAD_PT))
        .pointer_events(PointerEvents::BoxNone)
        .child(list)
        .into_element()
}

fn build_trigger(
    kind: TriggerKind,
    ctrl: GlassPopupController,
    test_id: Option<SharedString>,
) -> AnyElement {
    match kind {
        TriggerKind::RoundIcon {
            icon_name,
            a11y_label,
        } => {
            let cfg = GlassPopupTriggerConfig {
                height: TRIGGER_HEIGHT_PT,
                width: Some(TRIGGER_HEIGHT_PT),
                padding_x: 0.0,
                round: true,
                disabled: false,
                accessibility_label: Some(a11y_label),
                test_id,
            };
            let glyph = icon(icon_name, 18.0).text_color(tokens::foreground);
            glass_popup_trigger_shell(ctrl, cfg, glyph).into_element()
        }
        TriggerKind::Pill { label, icon_name } => {
            let cfg = GlassPopupTriggerConfig {
                height: TRIGGER_HEIGHT_PT,
                width: None,
                padding_x: 20.0,
                round: false,
                disabled: false,
                accessibility_label: Some(label.clone()),
                test_id,
            };
            let mut inner = view().flex_row().items_center().gap(px(8.0));
            if let Some(name) = icon_name {
                inner = inner.child(icon(name, 16.0).text_color(tokens::foreground));
            }
            inner = inner.child(
                text(label)
                    .text_size(px(15.0))
                    .line_height(px(20.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(tokens::foreground),
            );
            glass_popup_trigger_shell(ctrl, cfg, inner).into_element()
        }
        TriggerKind::Custom(el) => *el,
    }
}

impl IntoElement for GlassMenu {
    fn into_element(self) -> AnyElement {
        let initial_open = self
            .open
            .map_or(self.default_open, |sig| sig.get_untracked());
        let open_sig = self.open.unwrap_or_else(|| signal(initial_open));
        let ctrl = GlassPopupController::new(PopupMode::Grow, initial_open);
        let on_open_change = self.on_open_change;
        let on_open_for_cancel = on_open_change.as_ref().map(Rc::clone);
        let entries = Rc::new(self.entries);
        let min_width = self.min_width;
        let trigger_el = build_trigger(self.trigger, ctrl, self.test_id);
        let close_root: Rc<dyn Fn()> = Rc::new(move || {
            if open_sig.get_untracked() {
                open_sig.set(false);
                ctrl.set_open(false);
                if let Some(cb) = &on_open_for_cancel {
                    cb(false);
                }
            }
        });

        menu()
            .presentation(self.presentation)
            .placement(self.placement)
            .align(self.align)
            .offset(px(self.offset.0 - PANEL_PAD_PT))
            .margin(px(8.0))
            .open(move || Some(open_sig.get()))
            .popup_style(|s| s.bg(transparent_black()))
            .on_open_change(move |event: &MenuEvent| {
                if let MenuEvent::OpenChange(next, _reason) = event {
                    open_sig.set(*next);
                    ctrl.set_open(*next);
                    if let Some(cb) = &on_open_change {
                        cb(*next);
                    }
                }
            })
            .trigger(trigger_el)
            .child(dynamic(move || {
                render_entries_surface(&entries, ctrl, min_width, &close_root)
            }))
            .into_element()
    }
}
