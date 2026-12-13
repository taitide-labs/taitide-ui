//! Liquid Glass action dropdown menu (`GlassDropdownMenu`) built on [`GlassPopup`].

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::icons::{IconName, icon};
use crate::tokens;
use crate::ui::popup::{
    GlassPopupController, GlassPopupTriggerConfig, PopupMode, PopupOver, glass_popup,
};

#[cfg(test)]
mod tests;

const DEFAULT_MIN_WIDTH_PT: f32 = 192.0;
const TRIGGER_HEIGHT_PT: f32 = 48.0;

type ActionCallback = Rc<dyn Fn()>;

/// Actionable item inside [`GlassDropdownMenu`].
#[derive(Clone)]
#[non_exhaustive]
pub struct DropdownItem {
    /// Visible label text.
    pub label: SharedString,
    /// Optional leading stroke icon.
    pub icon: Option<IconName>,
    /// Optional trailing keyboard shortcut hint.
    pub shortcut: Option<SharedString>,
    /// Renders the item in destructive crimson styling.
    pub destructive: bool,
    /// Disables activation and dims the row.
    pub disabled: bool,
    /// Callback executed when the item is activated.
    pub on_select: Option<ActionCallback>,
}

impl DropdownItem {
    /// Creates an enabled dropdown action item with `label`.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            shortcut: None,
            destructive: false,
            disabled: false,
            on_select: None,
        }
    }

    /// Sets a leading stroke icon.
    pub fn icon(mut self, icon_name: IconName) -> Self {
        self.icon = Some(icon_name);
        self
    }

    /// Sets a trailing shortcut string (e.g. `"⌘D"`).
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Marks the item as destructive (e.g. `"Delete"`).
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// Marks the item as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches a selection handler.
    pub fn on_select(mut self, f: impl Fn() + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }
}

/// Entry inside a [`GlassDropdownMenu`] list.
#[derive(Clone)]
#[non_exhaustive]
pub enum DropdownEntry {
    /// Clickable action row.
    Item(DropdownItem),
    /// Horizontal hairline separator between item groups.
    Separator,
}

/// Liquid Glass dropdown action menu (`glass-dropdown-menu.tsx`) with `over: Center` morph default.
pub struct GlassDropdownMenu {
    trigger_label: SharedString,
    trigger_leading_icon: Option<IconName>,
    trigger_trailing_icon: Option<IconName>,
    entries: Vec<DropdownEntry>,
    over: PopupOver,
    open: Option<Signal<bool>>,
    default_open: bool,
    align: Align,
    min_width: f32,
    test_id: Option<SharedString>,
    on_open_change: Option<Rc<dyn Fn(bool)>>,
}

impl GlassDropdownMenu {
    /// Creates a dropdown menu triggered by a pill labeled `trigger_label` (e.g. `"Options"`).
    pub fn new(trigger_label: impl Into<SharedString>, entries: Vec<DropdownEntry>) -> Self {
        Self {
            trigger_label: trigger_label.into(),
            trigger_leading_icon: None,
            trigger_trailing_icon: Some(IconName::ChevronDown),
            entries,
            over: PopupOver::Center,
            open: None,
            default_open: false,
            align: Align::Center,
            min_width: DEFAULT_MIN_WIDTH_PT,
            test_id: None,
            on_open_change: None,
        }
    }

    /// Configures whether the menu unfolds over its trigger (`Center`, `Edge`) or on a gooey neck (`None`).
    pub fn over(mut self, over: PopupOver) -> Self {
        self.over = over;
        self
    }

    /// Sets an optional leading icon on the trigger pill.
    pub fn trigger_leading_icon(mut self, icon_name: Option<IconName>) -> Self {
        self.trigger_leading_icon = icon_name;
        self
    }

    /// Sets or clears the trailing chevron icon on the trigger pill.
    pub fn trigger_trailing_icon(mut self, icon_name: Option<IconName>) -> Self {
        self.trigger_trailing_icon = icon_name;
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

    /// Sets horizontal alignment relative to the trigger (`Align::Center` by default).
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Sets minimum menu width in points (`192.0` by default).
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

/// Convenience constructor for [`GlassDropdownMenu`].
pub fn glass_dropdown_menu(
    trigger_label: impl Into<SharedString>,
    entries: Vec<DropdownEntry>,
) -> GlassDropdownMenu {
    GlassDropdownMenu::new(trigger_label, entries)
}

fn render_dropdown_item(item: DropdownItem, ctrl: GlassPopupController) -> AnyElement {
    let destructive = item.destructive;
    let disabled = item.disabled;
    let ink = move || {
        if destructive {
            tokens::destructive()
        } else {
            tokens::foreground()
        }
    };

    let mut row = view()
        .flex_row()
        .items_center()
        .gap(px(10.0))
        .h(px(40.0))
        .px(px(14.0))
        .rounded(px(16.0))
        .role(AccessibilityRole::Menuitem)
        .disabled(disabled)
        .accessibility_state(move || AccessibilityState {
            disabled,
            ..AccessibilityState::default()
        });

    if let Some(icon_name) = item.icon {
        row = row.child(icon(icon_name, 16.0).text_color(ink));
    }
    row = row.child(
        text(item.label)
            .flex_1()
            .text_size(px(15.0))
            .line_height(px(20.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink),
    );
    if let Some(shortcut) = item.shortcut {
        row = row.child(
            tokens::text_ui(text(shortcut))
                .opacity(0.55)
                .text_color(tokens::muted_foreground),
        );
    }

    if disabled {
        row = row.opacity(0.4);
    } else {
        let on_select = item.on_select;
        row = row
            .cursor_pointer()
            .hover(move |s| {
                if destructive {
                    s.bg(move || tokens::destructive().opacity(0.12))
                } else {
                    s.bg(tokens::accent)
                }
            })
            .active(|s| s.bg(move || tokens::accent().opacity(0.85)))
            .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
            .on_press(move || {
                ctrl.on_item_select();
                ctrl.set_open(false);
                if let Some(cb) = &on_select {
                    cb();
                }
            });
    }

    row.into_element()
}

fn render_separator() -> AnyElement {
    view()
        .h(px(1.0))
        .mx(px(14.0))
        .my(px(4.0))
        .bg(tokens::border)
        .into_element()
}

impl IntoElement for GlassDropdownMenu {
    fn into_element(self) -> AnyElement {
        let mode = match self.over {
            PopupOver::None => PopupMode::Gooey,
            PopupOver::Center | PopupOver::Edge => PopupMode::Morph,
        };
        let initial_open = self
            .open
            .map_or(self.default_open, |sig| sig.get_untracked());
        let ctrl = GlassPopupController::new(mode, initial_open);
        let entries = Rc::new(self.entries);

        let mut trigger_content = view().flex_row().items_center().gap(px(8.0));
        if let Some(leading) = self.trigger_leading_icon {
            trigger_content =
                trigger_content.child(icon(leading, 16.0).text_color(tokens::foreground));
        }
        trigger_content = trigger_content.child(
            text(self.trigger_label.clone())
                .text_size(px(15.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tokens::foreground),
        );
        if let Some(trailing) = self.trigger_trailing_icon {
            trigger_content = trigger_content.child(
                icon(trailing, 16.0)
                    .opacity(0.6)
                    .text_color(tokens::foreground),
            );
        }

        let trigger_cfg = GlassPopupTriggerConfig {
            height: TRIGGER_HEIGHT_PT,
            width: None,
            padding_x: 24.0,
            round: false,
            disabled: false,
            accessibility_label: Some(self.trigger_label),
            test_id: self.test_id,
        };

        let mut popup = glass_popup(mode)
            .controller(ctrl)
            .over(self.over)
            .align(self.align)
            .min_width(self.min_width)
            .panel_radius(24.0)
            .panel_padding(6.0)
            .trigger_config(trigger_cfg)
            .trigger(trigger_content)
            .content(move || {
                let mut list = view().flex_col().gap(px(2.0)).role(AccessibilityRole::Menu);
                for entry in entries.iter() {
                    match entry {
                        DropdownEntry::Item(item) => {
                            list = list.child(render_dropdown_item(item.clone(), ctrl));
                        }
                        DropdownEntry::Separator => {
                            list = list.child(render_separator());
                        }
                    }
                }
                list.into_element()
            });

        if let Some(open_sig) = self.open {
            popup = popup.open(open_sig);
        } else {
            popup = popup.default_open(self.default_open);
        }
        if let Some(cb) = self.on_open_change {
            popup = popup.on_open_change(move |open| cb(open));
        }

        popup.into_element()
    }
}
