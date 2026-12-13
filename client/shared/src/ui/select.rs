//! Liquid Glass option picker (`GlassSelect`) built on [`GlassPopup`] in Gooey neck mode.

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::icons::{IconName, icon};
use crate::tokens;
use crate::ui::popup::{GlassPopupController, GlassPopupTriggerConfig, PopupMode, glass_popup};

#[cfg(test)]
mod tests;

const DEFAULT_WIDTH_PT: f32 = 256.0;
const TRIGGER_HEIGHT_PT: f32 = 48.0;

/// Single option entry inside [`GlassSelect`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SelectOption {
    /// Machine value emitted on selection.
    pub value: SharedString,
    /// Primary human-readable label.
    pub label: SharedString,
    /// Optional secondary description below the label.
    pub description: Option<SharedString>,
    /// Marks the option unselectable and visually dimmed.
    pub disabled: bool,
}

impl SelectOption {
    /// Creates an enabled option with `value` and `label`.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    /// Attaches a secondary description line beneath the label.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Marks whether this option cannot be selected.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

type SelectChangeHandler = Rc<dyn Fn(Option<SharedString>)>;

/// Liquid Glass option picker (`glass-select.tsx`) with gooey neck popup and check indicator.
pub struct GlassSelect {
    options: Vec<SelectOption>,
    label: Option<SharedString>,
    placeholder: SharedString,
    value: Option<Signal<Option<SharedString>>>,
    default_value: Option<SharedString>,
    disabled: bool,
    width: f32,
    accessibility_label: Option<SharedString>,
    test_id: Option<SharedString>,
    on_change: Option<SelectChangeHandler>,
}

impl GlassSelect {
    /// Creates a select picker with the given `options`.
    pub fn new(options: Vec<SelectOption>) -> Self {
        Self {
            options,
            label: None,
            placeholder: "Choose an option".into(),
            value: None,
            default_value: None,
            disabled: false,
            width: DEFAULT_WIDTH_PT,
            accessibility_label: None,
            test_id: None,
            on_change: None,
        }
    }

    /// Adds a field label rendered above the trigger pill (e.g. `"Delivery"`).
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets placeholder text shown when no value is chosen (e.g. `"Choose a speed"`).
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Binds a controlled value [`Signal`].
    pub fn value(mut self, value: Signal<Option<SharedString>>) -> Self {
        self.value = Some(value);
        self
    }

    /// Sets an initial value when uncontrolled.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Disables opening and dims the control.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the trigger and popup width in points (`256.0` by default).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Sets an explicit screen-reader label for the trigger.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets an explicit `test_id` on the trigger for headless tests.
    pub fn test_id(mut self, id: impl Into<SharedString>) -> Self {
        self.test_id = Some(id.into());
        self
    }

    /// Registers a callback invoked whenever the selected value changes.
    pub fn on_change(mut self, f: impl Fn(Option<SharedString>) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

/// Convenience constructor for [`GlassSelect`].
pub fn glass_select(options: Vec<SelectOption>) -> GlassSelect {
    GlassSelect::new(options)
}

fn find_option_label(
    options: &[SelectOption],
    selected: Option<&SharedString>,
) -> Option<SharedString> {
    let key = selected?;
    options
        .iter()
        .find(|opt| &opt.value == key)
        .map(|opt| opt.label.clone())
}

fn render_option_row(
    option: SelectOption,
    selected: Signal<Option<SharedString>>,
    ctrl: GlassPopupController,
    on_change: Option<SelectChangeHandler>,
) -> AnyElement {
    let value = option.value.clone();
    let value_for_sel = value.clone();
    let value_for_check = value.clone();
    let value_for_weight = value.clone();
    let disabled = option.disabled;
    let is_selected = move || selected.with(|cur| cur.as_ref() == Some(&value_for_sel));
    let is_checked = move || selected.with(|cur| cur.as_ref() == Some(&value_for_check));
    let is_bold = move || selected.with(|cur| cur.as_ref() == Some(&value_for_weight));

    let mut label_col = view().flex_1().flex_col().gap(px(2.0)).child(
        text(option.label.clone())
            .text_size(px(15.0))
            .line_height(px(20.0))
            .style_with(move |s| {
                let weight = if is_bold() {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                };
                s.font_weight(weight).text_color(tokens::foreground())
            }),
    );

    if let Some(desc) = option.description {
        label_col =
            label_col.child(tokens::text_caption(text(desc)).text_color(tokens::muted_foreground));
    }

    let check_slot = view()
        .w(px(18.0))
        .h(px(18.0))
        .items_center()
        .justify_center()
        .child(when(is_checked, move || {
            icon(IconName::Check, 15.0).text_color(tokens::foreground)
        }));

    let mut row = view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .min_h(px(40.0))
        .px(px(14.0))
        .py(px(8.0))
        .rounded(px(16.0))
        .role(AccessibilityRole::Option)
        .label(option.label.clone())
        .disabled(disabled)
        .accessibility_state(move || AccessibilityState {
            selected: is_selected(),
            disabled,
            ..AccessibilityState::default()
        })
        .child(label_col)
        .child(check_slot);

    if disabled {
        row = row.opacity(0.4);
    } else {
        row = row
            .cursor_pointer()
            .hover(|s| s.bg(tokens::accent))
            .active(|s| s.bg(move || tokens::accent().opacity(0.85)))
            .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
            .on_press(move || {
                ctrl.on_item_select();
                let next = Some(value.clone());
                let changed = selected.with_untracked(|cur| cur != &next);
                selected.set(next.clone());
                ctrl.set_open(false);
                if changed && let Some(cb) = &on_change {
                    cb(next);
                }
            });
    }

    row.into_element()
}

impl IntoElement for GlassSelect {
    fn into_element(self) -> AnyElement {
        let selected = self
            .value
            .unwrap_or_else(|| signal(self.default_value.clone()));
        let ctrl = GlassPopupController::new(PopupMode::Gooey, false);
        let options_rc = Rc::new(self.options);
        let placeholder = self.placeholder;
        let disabled = self.disabled;
        let width = self.width;
        let on_change = self.on_change;

        let trigger_options = Rc::clone(&options_rc);
        let trigger_placeholder = placeholder.clone();
        let trigger_row = view()
            .flex_1()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                text(move || {
                    selected.with(|cur| {
                        find_option_label(&trigger_options, cur.as_ref())
                            .unwrap_or_else(|| trigger_placeholder.clone())
                    })
                })
                .text_size(px(15.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::MEDIUM)
                .style_with(move |s| {
                    let has_value = selected.with(Option::is_some);
                    if has_value {
                        s.text_color(tokens::foreground())
                    } else {
                        s.text_color(tokens::muted_foreground())
                    }
                }),
            )
            .child(
                icon(IconName::ChevronDown, 16.0)
                    .opacity(0.6)
                    .text_color(tokens::foreground),
            );

        let a11y_label = self
            .accessibility_label
            .or_else(|| self.label.clone())
            .unwrap_or(placeholder);
        let trigger_cfg = GlassPopupTriggerConfig {
            height: TRIGGER_HEIGHT_PT,
            width: Some(width),
            padding_x: 18.0,
            round: false,
            disabled,
            accessibility_label: Some(a11y_label),
            test_id: self.test_id,
        };

        let list_options = Rc::clone(&options_rc);
        let popup = glass_popup(PopupMode::Gooey)
            .controller(ctrl)
            .align(Align::Start)
            .offset(px(12.0))
            .min_width(width)
            .panel_radius(24.0)
            .panel_padding(6.0)
            .trigger_config(trigger_cfg)
            .trigger(trigger_row)
            .content(move || {
                let mut list = view()
                    .flex_col()
                    .gap(px(2.0))
                    .role(AccessibilityRole::Listbox);
                for opt in list_options.iter() {
                    list = list.child(render_option_row(
                        opt.clone(),
                        selected,
                        ctrl,
                        on_change.as_ref().map(Rc::clone),
                    ));
                }
                list.into_element()
            });

        let mut container = view().flex_col().gap(px(8.0)).w(px(width));
        if let Some(field_label) = self.label {
            container = container.child(
                tokens::text_body_sm(text(field_label))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(tokens::foreground),
            );
        }
        container.child(popup).into_element()
    }
}
