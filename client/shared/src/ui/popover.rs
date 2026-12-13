//! Liquid Glass morphing popover (`GlassPopover`) unfolding in place over its trigger.

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::icons::{IconName, icon};
use crate::tokens;
use crate::ui::popup::{
    GlassPopupController, GlassPopupTriggerConfig, PopupMode, PopupOver, glass_popup,
};

#[cfg(test)]
mod tests;

const DEFAULT_WIDTH_PT: f32 = 288.0;
const TRIGGER_HEIGHT_PT: f32 = 48.0;

/// Visual emphasis variant for [`PopoverAction`] buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum PopoverActionVariant {
    /// Soft translucent capsule in the popover's own tone.
    #[default]
    Quiet,
    /// Solid primary capsule button.
    Solid,
}

/// Interactive button rendered inside [`GlassPopover`].
#[derive(Clone)]
#[non_exhaustive]
pub struct PopoverAction {
    /// Button text label.
    pub label: SharedString,
    /// Optional leading icon.
    pub icon: Option<IconName>,
    /// Visual tone (`Quiet` or `Solid`).
    pub variant: PopoverActionVariant,
    /// Closes the popover when pressed (`true` by default).
    pub close_on_press: bool,
    /// Callback invoked on press.
    pub on_press: Option<Rc<dyn Fn()>>,
}

impl PopoverAction {
    /// Creates a quiet popover action button that closes the popover on press.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            variant: PopoverActionVariant::Quiet,
            close_on_press: true,
            on_press: None,
        }
    }

    /// Sets a leading stroke icon.
    pub fn icon(mut self, icon_name: IconName) -> Self {
        self.icon = Some(icon_name);
        self
    }

    /// Sets the visual button variant (`Quiet` or `Solid`).
    pub fn variant(mut self, variant: PopoverActionVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Controls whether pressing this action closes the popover (`true` by default).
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
type CustomPopoverBody = Rc<dyn Fn(Rc<dyn Fn()>) -> AnyElement>;

/// Liquid Glass popover (`glass-popover.tsx`) unfolding in place via `PopupMode::Morph`.
pub struct GlassPopover {
    trigger_label: ReactiveLabel,
    trigger_icon: Option<IconName>,
    title: Option<SharedString>,
    description: Option<SharedString>,
    actions: Vec<PopoverAction>,
    custom_body: Option<CustomPopoverBody>,
    over: PopupOver,
    open: Option<Signal<bool>>,
    default_open: bool,
    width: f32,
    test_id: Option<SharedString>,
    on_open_change: Option<Rc<dyn Fn(bool)>>,
}

impl GlassPopover {
    /// Creates a morphing popover whose trigger displays `trigger_label`.
    pub fn new(trigger_label: impl Into<SharedString>) -> Self {
        let label = trigger_label.into();
        Self {
            trigger_label: Rc::new(move || label.clone()),
            trigger_icon: None,
            title: None,
            description: None,
            actions: Vec::new(),
            custom_body: None,
            over: PopupOver::Center,
            open: None,
            default_open: false,
            width: DEFAULT_WIDTH_PT,
            test_id: None,
            on_open_change: None,
        }
    }

    /// Creates a morphing popover whose trigger label updates reactively from `label_fn`.
    pub fn reactive(label_fn: impl Fn() -> SharedString + 'static) -> Self {
        Self {
            trigger_label: Rc::new(label_fn),
            trigger_icon: None,
            title: None,
            description: None,
            actions: Vec::new(),
            custom_body: None,
            over: PopupOver::Center,
            open: None,
            default_open: false,
            width: DEFAULT_WIDTH_PT,
            test_id: None,
            on_open_change: None,
        }
    }

    /// Sets an optional leading icon on the trigger pill (e.g. `IconName::AlarmClock`).
    pub fn trigger_icon(mut self, icon_name: IconName) -> Self {
        self.trigger_icon = Some(icon_name);
        self
    }

    /// Sets the heading title rendered inside the popover panel.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the muted description paragraph rendered below the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the interactive capsule actions rendered in the popover body.
    pub fn actions(mut self, actions: Vec<PopoverAction>) -> Self {
        self.actions = actions;
        self
    }

    /// Supplies a custom panel body builder receiving a `close` callback.
    pub fn content(mut self, builder: impl Fn(Rc<dyn Fn()>) -> AnyElement + 'static) -> Self {
        self.custom_body = Some(Rc::new(builder));
        self
    }

    /// Sets how the popover aligns over its trigger (`Center` by default).
    pub fn over(mut self, over: PopupOver) -> Self {
        self.over = over;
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

    /// Sets the popover panel width in points (`288.0` matching `w-72`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Sets an explicit `test_id` on the trigger for headless tests.
    pub fn test_id(mut self, id: impl Into<SharedString>) -> Self {
        self.test_id = Some(id.into());
        self
    }

    /// Registers a callback invoked when the popover opens or closes.
    pub fn on_open_change(mut self, f: impl Fn(bool) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(f));
        self
    }
}

/// Convenience constructor for [`GlassPopover`].
pub fn glass_popover(trigger_label: impl Into<SharedString>) -> GlassPopover {
    GlassPopover::new(trigger_label)
}

fn render_popover_action(
    action: PopoverAction,
    ctrl: GlassPopupController,
    close: Rc<dyn Fn()>,
) -> AnyElement {
    let variant = action.variant;
    let close_on_press = action.close_on_press;
    let on_press = action.on_press;

    let ink = move || match variant {
        PopoverActionVariant::Solid => tokens::primary_foreground(),
        PopoverActionVariant::Quiet => tokens::foreground(),
    };

    let mut btn = view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .h(px(40.0))
        .px(px(16.0))
        .rounded(tokens::RADIUS_PILL)
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .style_with(move |s| match variant {
            PopoverActionVariant::Solid => s.bg(tokens::primary()).justify_center(),
            PopoverActionVariant::Quiet => s.bg(tokens::foreground().opacity(0.08)),
        })
        .hover(move |s| match variant {
            PopoverActionVariant::Solid => s.bg(move || tokens::primary().opacity(0.9)),
            PopoverActionVariant::Quiet => s.bg(move || tokens::foreground().opacity(0.14)),
        })
        .active(|s| s.opacity(0.88))
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .on_press(move || {
            ctrl.on_item_select();
            if let Some(cb) = &on_press {
                cb();
            }
            if close_on_press {
                close();
            }
        });

    if let Some(icon_name) = action.icon {
        btn = btn.child(icon(icon_name, 16.0).text_color(ink));
    }
    btn = btn.child(
        tokens::text_body_sm(text(action.label))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ink),
    );
    btn.into_element()
}

impl IntoElement for GlassPopover {
    fn into_element(self) -> AnyElement {
        let initial_open = self
            .open
            .map_or(self.default_open, |sig| sig.get_untracked());
        let ctrl = GlassPopupController::new(PopupMode::Morph, initial_open);
        let ext_open = self.open;
        let close_fn: Rc<dyn Fn()> = Rc::new(move || {
            if let Some(sig) = ext_open {
                sig.set(false);
            }
            ctrl.set_open(false);
        });

        let label_fn = self.trigger_label;
        let a11y_label = label_fn();
        let mut trigger_content = view().flex_row().items_center().gap(px(8.0));
        if let Some(icon_name) = self.trigger_icon {
            trigger_content =
                trigger_content.child(icon(icon_name, 16.0).text_color(tokens::foreground));
        }
        trigger_content = trigger_content.child(
            text(move || label_fn())
                .text_size(px(15.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(tokens::foreground),
        );

        let trigger_cfg = GlassPopupTriggerConfig {
            height: TRIGGER_HEIGHT_PT,
            width: None,
            padding_x: 20.0,
            round: false,
            disabled: false,
            accessibility_label: Some(a11y_label),
            test_id: self.test_id,
        };

        let title = self.title;
        let description = self.description;
        let actions = Rc::new(self.actions);
        let custom_body = self.custom_body;
        let width = self.width;

        let mut popup = glass_popup(PopupMode::Morph)
            .controller(ctrl)
            .over(self.over)
            .align(Align::Center)
            .min_width(width)
            .max_width(width)
            .panel_radius(26.0)
            .panel_padding(16.0)
            .trigger_config(trigger_cfg)
            .trigger(trigger_content)
            .content(move || {
                let mut body = view().flex_col().gap(px(12.0));
                if let Some(t) = &title {
                    body = body.child(
                        text(t.clone())
                            .px(px(4.0))
                            .text_size(px(16.0))
                            .line_height(px(22.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .role(AccessibilityRole::Header)
                            .text_color(tokens::foreground),
                    );
                }
                if let Some(desc) = &description {
                    body = body.child(
                        tokens::text_body_sm(text(desc.clone()))
                            .px(px(4.0))
                            .text_color(tokens::muted_foreground),
                    );
                }
                if let Some(builder) = &custom_body {
                    body = body.child(builder(Rc::clone(&close_fn)));
                }
                if !actions.is_empty() {
                    let mut list = view().flex_col().gap(px(6.0));
                    for act in actions.iter() {
                        list = list.child(render_popover_action(
                            act.clone(),
                            ctrl,
                            Rc::clone(&close_fn),
                        ));
                    }
                    body = body.child(list);
                }
                body.into_element()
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
