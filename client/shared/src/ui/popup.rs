//! Shared Liquid Glass popup engine supporting `Gooey`, `Morph`, and `Grow` openings.

use std::rc::Rc;

use nsh_base::{PopoverEvent, popover};
use nsh_core::TransformKind;
use nsh_core::prelude::*;

use crate::motion::{
    GOOEY_CLOSE, MORPH_CROSS, MORPH_OPEN, PRESS, animate_raw_spring, animate_spring,
    animate_timing, gooey_close_spring, gooey_open_spring,
};
use crate::tokens;
use crate::ui::glass_layer::{
    BlobTarget, GlassLayerController, GlassMaterial, GlassOptics, GlassUnderlayConfig,
    glass_underlay,
};

#[cfg(test)]
mod tests;

const TRIGGER_PAD_PT: f32 = 16.0;
const PANEL_PAD_PT: f32 = 28.0;
const DEFAULT_TRIGGER_W: f32 = 160.0;
const DEFAULT_TRIGGER_H: f32 = 44.0;
const DEFAULT_PANEL_W: f32 = 220.0;
const DEFAULT_PANEL_H: f32 = 180.0;
const GOOEY_BLOB_Y_DU: f32 = 148.0;
const GOOEY_BLOB_HX_DU: f32 = 120.0;
const GOOEY_BLOB_HY_DU: f32 = 110.0;
const GOOEY_BLOB_R_DU: f32 = 24.0;
const GOOEY_BLOB_K_DU: f32 = 34.0;
const GOOEY_NECK_W_DU: f32 = 52.0;

/// Opening animation style for a Liquid Glass popup surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum PopupMode {
    /// Neck-stretching liquid blob emerging from the trigger (`GlassSelect`, default dropdown).
    #[default]
    Gooey,
    /// Surface unfolding in place over its trigger (`GlassPopover`, centered dropdown).
    Morph,
    /// Trigger glass growing directly into the menu surface (`GlassMenu`).
    Grow,
}

/// Alignment of a morphing popup relative to its trigger control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum PopupOver {
    /// Positioned beside the trigger with a gap (default for `Gooey` mode).
    #[default]
    None,
    /// Unfolds centered over the trigger button.
    Center,
    /// Unfolds from the trigger's edge.
    Edge,
}

/// Physics and state controller shared between a popup trigger and its glass surface.
#[derive(Clone, Copy)]
pub struct GlassPopupController {
    mode: PopupMode,
    open: Signal<bool>,
    trigger_ctrl: GlassLayerController,
    panel_ctrl: GlassLayerController,
    trigger_ready: Signal<bool>,
    panel_ready: Signal<bool>,
    panel_opacity: AnimatedValue,
    panel_scale_x: AnimatedValue,
    panel_scale_y: AnimatedValue,
    panel_offset_y: AnimatedValue,
    trigger_opacity: AnimatedValue,
    trigger_label_opacity: AnimatedValue,
}

impl GlassPopupController {
    /// Creates a new popup controller configured for `mode`.
    pub fn new(mode: PopupMode, initial_open: bool) -> Self {
        let trigger_ctrl = GlassLayerController::new(
            DEFAULT_TRIGGER_W,
            DEFAULT_TRIGGER_H,
            TRIGGER_PAD_PT,
            GlassOptics::CLEAR.frost_cover,
        );
        let panel_ctrl = GlassLayerController::new(
            DEFAULT_PANEL_W,
            DEFAULT_PANEL_H,
            PANEL_PAD_PT,
            GlassOptics::POPUP.frost_cover,
        );
        let initial_opacity = if initial_open { 1.0 } else { 0.0 };
        let initial_scale = if initial_open { 1.0 } else { 0.90 };
        let initial_trigger_vis = if initial_open && !matches!(mode, PopupMode::Gooey) {
            0.0
        } else {
            1.0
        };
        Self {
            mode,
            open: signal(initial_open),
            trigger_ctrl,
            panel_ctrl,
            trigger_ready: signal(false),
            panel_ready: signal(false),
            panel_opacity: animated_value(initial_opacity),
            panel_scale_x: animated_value(initial_scale),
            panel_scale_y: animated_value(initial_scale),
            panel_offset_y: animated_value(0.0),
            trigger_opacity: animated_value(initial_trigger_vis),
            trigger_label_opacity: animated_value(initial_trigger_vis),
        }
    }

    /// Returns the configured [`PopupMode`].
    pub fn mode(&self) -> PopupMode {
        self.mode
    }

    /// Reads whether the popup is currently open (reactive).
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    /// Reads whether the popup is open without establishing a reactive subscription.
    pub fn is_open_untracked(&self) -> bool {
        self.open.get_untracked()
    }

    /// Updates open state and drives the corresponding `Gooey` or `Morph` GPU springs.
    pub fn set_open(&self, next: bool) {
        self.open.set(next);
        match self.mode {
            PopupMode::Gooey => self.drive_gooey(next),
            PopupMode::Morph => self.drive_morph(next),
            PopupMode::Grow => self.drive_grow(next),
        }
    }

    /// Toggles the popup open state.
    pub fn toggle(&self) {
        let next = !self.open.get_untracked();
        self.set_open(next);
    }

    /// Fires press `GLOW` feedback on the panel and trigger when an item is chosen.
    pub fn on_item_select(&self) {
        self.panel_ctrl.trigger_glow_pulse();
        self.trigger_ctrl.trigger_glow_pulse();
    }

    /// Drives trigger hover liquid wobble while the popup is closed.
    pub fn on_trigger_hover(&self, hovered: bool) {
        if self.open.get_untracked() {
            return;
        }
        if hovered {
            self.trigger_ctrl.on_hover_enter();
        } else {
            self.trigger_ctrl.on_hover_leave();
        }
    }

    /// Aims the directional specular rim highlight on the trigger.
    pub fn on_trigger_mouse_move(&self, local_pos: Point<Points>) {
        if !self.open.get_untracked() {
            self.trigger_ctrl.on_mouse_move(local_pos);
        }
    }

    /// Drives press swell and `GLOW` on trigger press-down.
    pub fn on_trigger_press_down(&self, local_pos: Point<Points>) {
        self.trigger_ctrl.on_press_down(local_pos, true, dark());
    }

    /// Releases trigger press swell on press-up.
    pub fn on_trigger_press_up(&self, hovered: bool) {
        self.trigger_ctrl.on_press_up(hovered);
    }

    /// Synchronizes trigger shader geometry with NSH layout bounds.
    pub fn sync_trigger_layout(&self, bounds: &Bounds<Points>) {
        self.trigger_ctrl.sync_layout(bounds);
    }

    /// Synchronizes panel shader geometry with NSH layout bounds.
    pub fn sync_panel_layout(&self, bounds: &Bounds<Points>) {
        self.panel_ctrl.sync_layout(bounds);
    }

    /// Returns the trigger's [`GlassLayerController`].
    pub fn trigger_controller(&self) -> GlassLayerController {
        self.trigger_ctrl
    }

    /// Returns the panel's [`GlassLayerController`].
    pub fn panel_controller(&self) -> GlassLayerController {
        self.panel_ctrl
    }

    /// Returns the shader readiness signal for the trigger surface.
    pub fn trigger_ready(&self) -> Signal<bool> {
        self.trigger_ready
    }

    /// Returns the shader readiness signal for the panel surface.
    pub fn panel_ready(&self) -> Signal<bool> {
        self.panel_ready
    }

    /// Returns the animated opacity of the popup panel.
    pub fn panel_opacity(&self) -> AnimatedValue {
        self.panel_opacity
    }

    /// Returns the animated horizontal scale of the popup panel.
    pub fn panel_scale_x(&self) -> AnimatedValue {
        self.panel_scale_x
    }

    /// Returns the animated vertical scale of the popup panel.
    pub fn panel_scale_y(&self) -> AnimatedValue {
        self.panel_scale_y
    }

    /// Returns the animated vertical offset of the popup panel.
    pub fn panel_offset_y(&self) -> AnimatedValue {
        self.panel_offset_y
    }

    /// Returns the animated opacity of the entire trigger shell (fades to `0` while open in `Morph` / `Grow`).
    pub fn trigger_opacity(&self) -> AnimatedValue {
        self.trigger_opacity
    }

    /// Returns the animated opacity of the trigger's inner label.
    pub fn trigger_label_opacity(&self) -> AnimatedValue {
        self.trigger_label_opacity
    }

    fn drive_gooey(&self, open: bool) {
        let spring = if open {
            gooey_open_spring()
        } else {
            gooey_close_spring()
        };
        let target = if open {
            BlobTarget {
                x: 0.0,
                y: GOOEY_BLOB_Y_DU,
                hx: GOOEY_BLOB_HX_DU,
                hy: GOOEY_BLOB_HY_DU,
                r: GOOEY_BLOB_R_DU,
                k: GOOEY_BLOB_K_DU,
            }
        } else {
            BlobTarget {
                x: 0.0,
                y: 0.0,
                hx: 0.0,
                hy: 0.0,
                r: GOOEY_BLOB_R_DU,
                k: 0.0,
            }
        };
        self.trigger_ctrl.set_blob(target, spring);
        animate_raw_spring(&self.trigger_ctrl.blob_neck_x, 0.0, spring);
        animate_raw_spring(
            &self.trigger_ctrl.blob_neck_w,
            if open { GOOEY_NECK_W_DU } else { 0.0 },
            spring,
        );
        if open {
            self.panel_opacity.set(0.0);
            self.panel_scale_x.set(0.92);
            self.panel_scale_y.set(0.84);
            self.panel_offset_y.set(-8.0);
            animate_timing(&self.panel_opacity, 1.0, 160.0, Easing::EaseOut);
            animate_raw_spring(&self.panel_scale_x, 1.0, spring);
            animate_raw_spring(&self.panel_scale_y, 1.0, spring);
            animate_raw_spring(&self.panel_offset_y, 0.0, spring);
        } else {
            animate_timing(&self.panel_opacity, 0.0, 120.0, Easing::EaseIn);
            animate_spring(&self.panel_scale_x, 0.94, GOOEY_CLOSE);
            animate_spring(&self.panel_scale_y, 0.88, GOOEY_CLOSE);
            animate_spring(&self.panel_offset_y, -6.0, GOOEY_CLOSE);
        }
        animate_timing(&self.trigger_opacity, 1.0, 120.0, Easing::EaseOut);
        animate_timing(&self.trigger_label_opacity, 1.0, 120.0, Easing::EaseOut);
    }

    fn drive_morph(&self, open: bool) {
        self.trigger_ctrl
            .set_blob(BlobTarget::default(), MORPH_OPEN.to_spring());
        if open {
            self.panel_opacity.set(0.0);
            self.panel_scale_x.set(0.86);
            self.panel_scale_y.set(0.78);
            self.panel_offset_y.set(6.0);
            animate_timing(&self.panel_opacity, 1.0, 180.0, Easing::EaseOut);
            animate_spring(&self.panel_scale_x, 1.0, MORPH_CROSS);
            animate_spring(&self.panel_scale_y, 1.0, MORPH_OPEN);
            animate_spring(&self.panel_offset_y, 0.0, PRESS);
            animate_timing(&self.trigger_opacity, 0.0, 110.0, Easing::EaseOut);
            animate_timing(&self.trigger_label_opacity, 0.0, 110.0, Easing::EaseOut);
        } else {
            animate_timing(&self.panel_opacity, 0.0, 140.0, Easing::EaseIn);
            animate_spring(&self.panel_scale_x, 0.90, MORPH_OPEN);
            animate_spring(&self.panel_scale_y, 0.86, MORPH_OPEN);
            animate_spring(&self.panel_offset_y, 4.0, MORPH_OPEN);
            animate_timing(&self.trigger_opacity, 1.0, 220.0, Easing::EaseOut);
            animate_timing(&self.trigger_label_opacity, 1.0, 220.0, Easing::EaseOut);
        }
    }

    fn drive_grow(&self, open: bool) {
        if open {
            self.panel_opacity.set(0.0);
            self.panel_scale_x.set(0.82);
            self.panel_scale_y.set(0.80);
            self.panel_offset_y.set(-6.0);
            animate_timing(&self.panel_opacity, 1.0, 160.0, Easing::EaseOut);
            animate_spring(&self.panel_scale_x, 1.0, MORPH_CROSS);
            animate_spring(&self.panel_scale_y, 1.0, MORPH_OPEN);
            animate_spring(&self.panel_offset_y, 0.0, MORPH_CROSS);
            animate_timing(&self.trigger_opacity, 0.0, 90.0, Easing::EaseOut);
            animate_timing(&self.trigger_label_opacity, 0.0, 90.0, Easing::EaseOut);
        } else {
            animate_timing(&self.panel_opacity, 0.0, 120.0, Easing::EaseIn);
            animate_spring(&self.panel_scale_x, 0.88, GOOEY_CLOSE);
            animate_spring(&self.panel_scale_y, 0.86, GOOEY_CLOSE);
            animate_spring(&self.panel_offset_y, -4.0, GOOEY_CLOSE);
            animate_timing(&self.trigger_opacity, 1.0, 180.0, Easing::EaseOut);
            animate_timing(&self.trigger_label_opacity, 1.0, 180.0, Easing::EaseOut);
        }
    }
}

/// Visual layout configuration for a popup trigger shell.
#[derive(Debug, Clone, PartialEq)]
pub struct GlassPopupTriggerConfig {
    /// Height in points (`48.0` matches `h-12`).
    pub height: f32,
    /// Optional fixed width in points (`None` fits content).
    pub width: Option<f32>,
    /// Horizontal padding in points (`0.0` for circular icon triggers).
    pub padding_x: f32,
    /// When `true`, renders a full circular pill (`width == height`).
    pub round: bool,
    /// Disables pointer feedback and dims the trigger.
    pub disabled: bool,
    /// Optional accessibility name read by screen readers.
    pub accessibility_label: Option<SharedString>,
    /// Optional test identifier for `nsh_testing::Headless`.
    pub test_id: Option<SharedString>,
}

impl Default for GlassPopupTriggerConfig {
    fn default() -> Self {
        Self {
            height: 48.0,
            width: None,
            padding_x: 20.0,
            round: false,
            disabled: false,
            accessibility_label: None,
            test_id: None,
        }
    }
}

/// Builds a Liquid Glass trigger `View` safe for `nsh-base` trigger slots (never nests a `Button`).
pub fn glass_popup_trigger_shell(
    ctrl: GlassPopupController,
    config: GlassPopupTriggerConfig,
    content: impl IntoElement,
) -> View {
    let hovered = signal(false);
    let ready = ctrl.trigger_ready();
    let underlay_cfg = GlassUnderlayConfig {
        material: GlassMaterial::Clear,
        optics: GlassOptics::CLEAR,
        pad: TRIGGER_PAD_PT,
        render_scale: 1.0,
    };
    let underlay = glass_underlay(
        ctrl.trigger_controller(),
        underlay_cfg,
        || tokens::stage_rgb(dark()),
        || tokens::surface_rgb(dark()),
        ready,
    );
    let disabled = config.disabled;
    let trigger_opacity = ctrl.trigger_opacity();
    let label_opacity = ctrl.trigger_label_opacity();
    let fades_shell = !matches!(ctrl.mode(), PopupMode::Gooey);

    let mut shell = view()
        .relative()
        .flex_row()
        .items_center()
        .justify_center()
        .h(px(config.height))
        .rounded(tokens::RADIUS_PILL)
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .border_1()
        .when(fades_shell, |v| v.bind_opacity(&trigger_opacity))
        .style_with(move |s| {
            let base = if ready.get() {
                s.border_color(rgba(0x0000_0000)).bg(rgba(0x0000_0000))
            } else {
                s.border_color(tokens::border_strong())
                    .bg(tokens::surface().opacity(0.84))
            };
            if disabled { base.opacity(0.45) } else { base }
        })
        .focus_visible(|s| s.outline(px(2.0)).outline_color(tokens::ring))
        .on_layout(move |bounds: &Bounds<Points>| ctrl.sync_trigger_layout(bounds))
        .on_mouse_enter(move |_: &MouseEvent| {
            if !disabled {
                hovered.set(true);
                ctrl.on_trigger_hover(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            hovered.set(false);
            ctrl.on_trigger_hover(false);
        })
        .on_mouse_move(move |event: &MouseEvent| {
            if !disabled {
                ctrl.on_trigger_mouse_move(event.position);
            }
        })
        .on_press_down(move |event: &PressEvent| {
            if !disabled {
                ctrl.on_trigger_press_down(event.position);
            }
        })
        .on_press_up(move |_: &PressEvent| {
            if !disabled {
                ctrl.on_trigger_press_up(hovered.get_untracked());
            }
        })
        .child(underlay)
        .child(
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .justify_center()
                .bind_opacity(&label_opacity)
                .child(content),
        );

    if config.round {
        shell = shell.w(px(config.height)).px(px(0.0));
    } else {
        shell = shell.px(px(config.padding_x));
        if let Some(w) = config.width {
            shell = shell.w(px(w));
        }
    }
    if let Some(label) = config.accessibility_label {
        shell = shell.label(label);
    }
    if let Some(id) = config.test_id {
        shell = shell.test_id(&id);
    }
    shell
}

/// Builds a frosted Liquid Glass popup surface wrapping `content` above `glass_underlay`.
pub fn glass_popup_surface(
    ctrl: GlassPopupController,
    min_width: Option<f32>,
    max_width: Option<f32>,
    radius: f32,
    padding: f32,
    content: impl IntoElement,
) -> View {
    let ready = ctrl.panel_ready();
    let optics = GlassOptics {
        corner_radius: radius,
        ..GlassOptics::POPUP
    };
    let underlay_cfg = GlassUnderlayConfig {
        material: GlassMaterial::Frosted,
        optics,
        pad: PANEL_PAD_PT,
        render_scale: 0.75,
    };
    let underlay = glass_underlay(
        ctrl.panel_controller(),
        underlay_cfg,
        || tokens::stage_rgb(dark()),
        || tokens::surface_rgb(dark()),
        ready,
    );
    let opacity = ctrl.panel_opacity();
    let scale_x = ctrl.panel_scale_x();
    let scale_y = ctrl.panel_scale_y();
    let offset_y = ctrl.panel_offset_y();

    let mut panel = view()
        .relative()
        .flex_col()
        .rounded(px(radius))
        .p(px(padding))
        .border_1()
        .bind_opacity(&opacity)
        .bind_transform(TransformKind::ScaleX, &scale_x)
        .bind_transform(TransformKind::ScaleY, &scale_y)
        .bind_translate_y(&offset_y)
        .style_with(move |s| {
            if ready.get() {
                s.border_color(rgba(0x0000_0000)).bg(rgba(0x0000_0000))
            } else {
                s.border_color(tokens::border_strong())
                    .bg(tokens::surface().opacity(0.92))
                    .shadow_xl()
            }
        })
        .on_layout(move |bounds: &Bounds<Points>| ctrl.sync_panel_layout(bounds))
        .child(underlay)
        .child(view().relative().flex_col().child(content));

    if let Some(min_w) = min_width {
        panel = panel.min_w(px(min_w));
    }
    if let Some(max_w) = max_width {
        panel = panel.max_w(px(max_w));
    }
    view()
        .p(px(PANEL_PAD_PT))
        .pointer_events(PointerEvents::BoxNone)
        .child(panel)
}

type PopupContentBuilder = Rc<dyn Fn() -> AnyElement>;
type PopupOpenHandler = Rc<dyn Fn(bool)>;

/// Composable Liquid Glass popup built on `nsh_base::popover` with `Gooey`, `Morph`, and `Grow` modes.
pub struct GlassPopup {
    mode: PopupMode,
    over: PopupOver,
    open: Option<Signal<bool>>,
    default_open: bool,
    placement: Placement,
    align: Align,
    offset: Option<Points>,
    min_width: Option<f32>,
    max_width: Option<f32>,
    panel_radius: f32,
    panel_padding: f32,
    trigger_config: GlassPopupTriggerConfig,
    controller: Option<GlassPopupController>,
    on_open_change: Option<PopupOpenHandler>,
    trigger_content: Option<AnyElement>,
    panel_content: Option<PopupContentBuilder>,
}

impl GlassPopup {
    /// Creates a new popup configured with `mode`.
    pub fn new(mode: PopupMode) -> Self {
        Self {
            mode,
            over: PopupOver::None,
            open: None,
            default_open: false,
            placement: Placement::Bottom,
            align: Align::Center,
            offset: None,
            min_width: Some(192.0),
            max_width: None,
            panel_radius: 24.0,
            panel_padding: 6.0,
            trigger_config: GlassPopupTriggerConfig::default(),
            controller: None,
            on_open_change: None,
            trigger_content: None,
            panel_content: None,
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

    /// Sets whether the popup unfolds over its trigger (`Center` / `Edge`) or beside it (`None`).
    pub fn over(mut self, over: PopupOver) -> Self {
        self.over = over;
        self
    }

    /// Sets the preferred anchor side (`Placement::Bottom` by default).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets alignment along the anchor side (`Align::Center` by default).
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Overrides the gap between trigger and popup surface.
    pub fn offset(mut self, offset: Points) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Sets minimum popup panel width in points.
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = Some(width);
        self
    }

    /// Sets maximum popup panel width in points.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width);
        self
    }

    /// Sets corner radius of the popup surface in points.
    pub fn panel_radius(mut self, radius: f32) -> Self {
        self.panel_radius = radius;
        self
    }

    /// Sets inner padding of the popup surface in points.
    pub fn panel_padding(mut self, padding: f32) -> Self {
        self.panel_padding = padding;
        self
    }

    /// Configures the trigger pill shell geometry and accessibility attributes.
    pub fn trigger_config(mut self, config: GlassPopupTriggerConfig) -> Self {
        self.trigger_config = config;
        self
    }

    /// Supplies an externally created [`GlassPopupController`] so children can fire `on_item_select`.
    pub fn controller(mut self, controller: GlassPopupController) -> Self {
        self.controller = Some(controller);
        self
    }

    /// Registers a callback invoked whenever the popup opens or closes.
    pub fn on_open_change(mut self, f: impl Fn(bool) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(f));
        self
    }

    /// Sets the content rendered inside the Liquid Glass trigger pill.
    pub fn trigger(mut self, content: impl IntoElement) -> Self {
        self.trigger_content = Some(content.into_element());
        self
    }

    /// Sets the lazy builder for the popup panel content.
    pub fn content(mut self, builder: impl Fn() -> AnyElement + 'static) -> Self {
        self.panel_content = Some(Rc::new(builder));
        self
    }
}

/// Convenience constructor for [`GlassPopup`].
pub fn glass_popup(mode: PopupMode) -> GlassPopup {
    GlassPopup::new(mode)
}

fn resolved_offset(over: PopupOver, explicit: Option<Points>, trigger_h: f32) -> Points {
    if let Some(custom) = explicit {
        return custom;
    }
    match over {
        PopupOver::None => px(12.0),
        PopupOver::Center => px(-(trigger_h * 0.5)),
        PopupOver::Edge => px(-trigger_h),
    }
}

impl IntoElement for GlassPopup {
    fn into_element(self) -> AnyElement {
        let initial_open = self
            .open
            .map_or(self.default_open, |sig| sig.get_untracked());
        let ctrl = self
            .controller
            .unwrap_or_else(|| GlassPopupController::new(self.mode, initial_open));
        let controlled = self.open;
        if let Some(ext) = controlled {
            effect(move || {
                let next = ext.get();
                if ctrl.is_open_untracked() != next {
                    ctrl.set_open(next);
                }
            });
        }
        let trigger_h = self.trigger_config.height;
        let offset = px(resolved_offset(self.over, self.offset, trigger_h).0 - PANEL_PAD_PT);
        let on_open_change = self.on_open_change;
        let trigger_inner = self
            .trigger_content
            .unwrap_or_else(|| view().into_element());
        let trigger_el = glass_popup_trigger_shell(ctrl, self.trigger_config, trigger_inner);
        let panel_builder = self.panel_content;
        let min_w = self.min_width;
        let max_w = self.max_width;
        let radius = self.panel_radius;
        let padding = self.panel_padding;

        let mut pop = popover()
            .placement(self.placement)
            .align(self.align)
            .offset(offset)
            .margin(px(8.0))
            .close_on_escape(true)
            .close_on_press_outside(true)
            .on_open_change(move |event: &PopoverEvent| {
                if let PopoverEvent::OpenChange(next, _reason) = event {
                    if let Some(ext) = controlled {
                        ext.set(*next);
                    }
                    ctrl.set_open(*next);
                    if let Some(cb) = &on_open_change {
                        cb(*next);
                    }
                }
            })
            .trigger(trigger_el)
            .child(dynamic(move || {
                let body = panel_builder
                    .as_ref()
                    .map_or_else(|| view().into_element(), |b| b());
                glass_popup_surface(ctrl, min_w, max_w, radius, padding, body)
            }));

        if let Some(ext) = controlled {
            pop = pop.open(move || Some(ext.get()));
        } else {
            pop = pop.open(move || Some(ctrl.is_open()));
        }
        pop.into_element()
    }
}
