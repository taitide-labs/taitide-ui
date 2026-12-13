//! Liquid Glass `GlassButtonGroup` cohesive shared-body button clusters and toolbar bar,
//! supporting hover/focus label reveal, clear mirror bodies, and overflow menu triggers.

#[cfg(test)]
mod tests;

use std::rc::Rc;

use nsh_base::{button, toolbar, toolbar_group, toolbar_separator};
use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

use crate::icons::{IconName, icon};
use crate::tokens::{BORDER_HAIRLINE, RADIUS_PILL, foreground, ring, stage_rgb, surface_rgb};
use crate::ui::glass_layer::{
    GlassLayerController, GlassMaterial, GlassOptics, GlassSize, GlassUnderlayConfig,
    glass_underlay,
};

const PAD_PT: f32 = 24.0;

/// Layout axis for [`GlassButtonGroup`] and [`GlassButtonGroupBar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GlassGroupOrientation {
    /// Side-by-side horizontal pill cluster.
    #[default]
    Horizontal,
    /// Vertically stacked rounded cluster.
    Vertical,
}

impl GlassGroupOrientation {
    fn to_axis(self) -> Axis {
        match self {
            Self::Horizontal => Axis::Horizontal,
            Self::Vertical => Axis::Vertical,
        }
    }
}

#[derive(Clone, Copy)]
struct GroupMetrics {
    body_pad: f32,
    stacked_radius: f32,
    item_h: f32,
    item_pad_x: f32,
    item_gap: f32,
    font: f32,
    icon: f32,
    sep_h: f32,
}

fn group_metrics(size: GlassSize) -> GroupMetrics {
    match size {
        GlassSize::Sm => GroupMetrics {
            body_pad: 2.0,
            stacked_radius: 16.0,
            item_h: 28.0,
            item_pad_x: 12.0,
            item_gap: 6.0,
            font: 13.0,
            icon: 14.0,
            sep_h: 14.0,
        },
        GlassSize::Md => GroupMetrics {
            body_pad: 4.0,
            stacked_radius: 20.0,
            item_h: 32.0,
            item_pad_x: 14.0,
            item_gap: 8.0,
            font: 14.0,
            icon: 16.0,
            sep_h: 16.0,
        },
        GlassSize::Lg | GlassSize::Xl => GroupMetrics {
            body_pad: 4.0,
            stacked_radius: 24.0,
            item_h: 40.0,
            item_pad_x: 18.0,
            item_gap: 8.0,
            font: 15.0,
            icon: 18.0,
            sep_h: 20.0,
        },
    }
}

fn rgb_to_hsla(rgb: [f32; 3], a: f32) -> Hsla {
    Rgba {
        r: rgb[0],
        g: rgb[1],
        b: rgb[2],
        a,
    }
    .into()
}

/// One action item inside a [`GlassButtonGroup`].
pub struct GlassButtonGroupItem {
    icon: Option<IconName>,
    label: Option<SharedString>,
    reveal: Option<SharedString>,
    always_open: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    test_id: Option<&'static str>,
    on_press: Option<Rc<dyn Fn()>>,
}

impl GlassButtonGroupItem {
    /// Creates an icon-only button item with an explicit accessible name.
    pub fn icon(icon: IconName, accessibility_label: impl Into<SharedString>) -> Self {
        Self {
            icon: Some(icon),
            label: None,
            reveal: None,
            always_open: false,
            disabled: false,
            accessibility_label: Some(accessibility_label.into()),
            test_id: None,
            on_press: None,
        }
    }

    /// Creates a text-only button item.
    pub fn label(label: impl Into<SharedString>) -> Self {
        Self {
            icon: None,
            label: Some(label.into()),
            reveal: None,
            always_open: false,
            disabled: false,
            accessibility_label: None,
            test_id: None,
            on_press: None,
        }
    }

    /// Creates a button item displaying both an icon and a static label.
    pub fn icon_and_label(icon: IconName, label: impl Into<SharedString>) -> Self {
        Self {
            icon: Some(icon),
            label: Some(label.into()),
            reveal: None,
            always_open: true,
            disabled: false,
            accessibility_label: None,
            test_id: None,
            on_press: None,
        }
    }

    /// Reveals `word` smoothly beside the icon on hover or keyboard focus.
    pub fn reveal(mut self, word: impl Into<SharedString>) -> Self {
        let shared: SharedString = word.into();
        if self.accessibility_label.is_none() {
            self.accessibility_label = Some(shared.clone());
        }
        self.reveal = Some(shared);
        self
    }

    /// Keeps a `reveal` label expanded persistently (matching desktop `--glass-open: 1`).
    pub fn always_open(mut self, open: bool) -> Self {
        self.always_open = open;
        self
    }

    /// Disables activation of this item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the accessible label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets a stable test identifier.
    pub fn test_id(mut self, id: &'static str) -> Self {
        self.test_id = Some(id);
        self
    }

    /// Registers the item press handler.
    pub fn on_press(mut self, handler: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(handler));
        self
    }
}

enum GroupEntry {
    Item(GlassButtonGroupItem),
    Separator,
    Text(SharedString),
    Custom(Box<AnyElement>),
}

/// Cohesive Liquid Glass body holding one or more related actions sharing a single lens.
pub struct GlassButtonGroup {
    orientation: GlassGroupOrientation,
    size: GlassSize,
    material: GlassMaterial,
    tint: Option<f32>,
    tint_rgb: Option<[f32; 3]>,
    text_color: Option<AdaptiveColor>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    test_id: Option<&'static str>,
    entries: Vec<GroupEntry>,
}

impl Default for GlassButtonGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl GlassButtonGroup {
    /// Creates an empty horizontal tinted white Liquid Glass button group.
    pub fn new() -> Self {
        Self {
            orientation: GlassGroupOrientation::Horizontal,
            size: GlassSize::Md,
            material: GlassMaterial::Tinted,
            tint: None,
            tint_rgb: None,
            text_color: None,
            disabled: false,
            accessibility_label: None,
            test_id: None,
            entries: Vec::new(),
        }
    }

    /// Sets horizontal or vertical layout orientation.
    pub fn orientation(mut self, orientation: GlassGroupOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets item height and padding scale (`Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: GlassSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the surface material (`Tinted` default, or `Clear` / `Frosted`).
    pub fn material(mut self, material: GlassMaterial) -> Self {
        self.material = material;
        self
    }

    /// Sets clear/frosted tint cover opacity (`0.0..=1.0`).
    pub fn tint(mut self, tint: f32) -> Self {
        self.tint = Some(tint.clamp(0.0, 1.0));
        self
    }

    /// Sets a custom normalized RGB surface tint color.
    pub fn tint_rgb(mut self, rgb: [f32; 3]) -> Self {
        self.tint_rgb = Some(rgb);
        self
    }

    /// Overrides the label and icon ink color for items inside this group.
    pub fn text_color(mut self, color: AdaptiveColor) -> Self {
        self.text_color = Some(color);
        self
    }

    /// Disables all items inside this group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible name of the group.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets a stable test identifier on the group body.
    pub fn test_id(mut self, id: &'static str) -> Self {
        self.test_id = Some(id);
        self
    }

    /// Appends a [`GlassButtonGroupItem`] into this shared glass body.
    pub fn item(mut self, item: GlassButtonGroupItem) -> Self {
        self.entries.push(GroupEntry::Item(item));
        self
    }

    /// Appends a hairline separator between neighboring items.
    pub fn separator(mut self) -> Self {
        self.entries.push(GroupEntry::Separator);
        self
    }

    /// Appends a non-interactive text badge/counter inside the group.
    pub fn text_item(mut self, label: impl Into<SharedString>) -> Self {
        self.entries.push(GroupEntry::Text(label.into()));
        self
    }

    /// Appends a custom child element (such as an overflow menu trigger) inside the glass body.
    pub fn custom(mut self, child: impl IntoElement) -> Self {
        self.entries
            .push(GroupEntry::Custom(Box::new(child.into_element())));
        self
    }
}

fn render_group_item(
    item: GlassButtonGroupItem,
    metrics: GroupMetrics,
    ink: AdaptiveColor,
    group_disabled: bool,
    ctrl: GlassLayerController,
    hovered_group: Signal<bool>,
    pointer_pos: Signal<Point<Points>>,
) -> AnyElement {
    let disabled = group_disabled || item.disabled;
    let revealed = signal(item.always_open);
    let reveal_word = item.reveal.clone();
    let static_label = item.label.clone();
    let has_reveal = reveal_word.is_some() && !item.always_open;
    let on_press = item.on_press;
    let icon_name = item.icon;
    let a11y_label = item
        .accessibility_label
        .or_else(|| reveal_word.clone())
        .or_else(|| static_label.clone());

    let shown_word = reveal_word.or(static_label);
    let has_text_slot = shown_word.is_some();

    let btn = button()
        .disabled(disabled)
        .when_some(a11y_label, |b, l| b.accessibility_label(l))
        .when_some(item.test_id, |b, id| b.test_id(id))
        .flex_row()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .h(px(metrics.item_h))
        .min_w(px(metrics.item_h))
        .rounded(RADIUS_PILL)
        .style_with(move |s| {
            let expanded = !has_reveal || revealed.get();
            if expanded && has_text_slot {
                s.px(px(metrics.item_pad_x)).gap(px(metrics.item_gap))
            } else {
                s.px(px(0.0)).gap(px(0.0))
            }
        })
        .focus_visible(|s| s.outline(px(2.0)).outline_color(ring))
        .disabled_style(|s| s.opacity(0.4))
        .on_mouse_enter(move |_: &MouseEvent| {
            if has_reveal && !disabled {
                revealed.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            if has_reveal {
                revealed.set(false);
            }
        })
        .on_press_down(move || {
            if !disabled {
                ctrl.on_press_down(pointer_pos.get_untracked(), true, dark());
            }
        })
        .on_press_up(move || {
            ctrl.on_press_up(hovered_group.get_untracked());
        })
        .on_press(move || {
            if !disabled && let Some(cb) = &on_press {
                cb();
            }
        });

    let btn = match icon_name {
        Some(name) => btn.child(icon(name, metrics.icon).text_color(ink)),
        None => btn,
    };

    let btn = match shown_word {
        Some(word) => {
            if has_reveal {
                btn.child(when(
                    move || revealed.get(),
                    move || {
                        text(word.clone())
                            .text_size(px(metrics.font))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(ink)
                    },
                ))
            } else {
                btn.child(
                    text(word)
                        .text_size(px(metrics.font))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(ink),
                )
            }
        }
        None => btn,
    };

    btn.into_element()
}

fn group_optics(material: GlassMaterial, vertical: bool, tint: Option<f32>) -> (GlassOptics, f32) {
    let mut optics = match material {
        GlassMaterial::Clear => GlassOptics::CLEAR,
        GlassMaterial::Tinted => GlassOptics::TINTED,
        GlassMaterial::Frosted => GlassOptics::FROSTED,
    };
    if vertical {
        optics.shadow_offset *= 0.35;
        optics.shadow_soft *= 0.35;
        optics.corner_radius = 24.0;
    }
    let frost = match (material, tint) {
        (GlassMaterial::Tinted, _) => 1.0,
        (_, Some(t)) => t.clamp(0.0, 1.0),
        (GlassMaterial::Clear | GlassMaterial::Frosted, None) => optics.frost_cover,
    };
    optics.frost_cover = frost;
    (optics, frost)
}

fn group_fallback_bg(material: GlassMaterial, custom_tint: Option<[f32; 3]>) -> AdaptiveColor {
    match material {
        GlassMaterial::Clear => AdaptiveColor::new(
            rgb_to_hsla([1.0, 1.0, 1.0], 0.65),
            rgb_to_hsla([1.0, 1.0, 1.0], 0.12),
        ),
        GlassMaterial::Frosted => AdaptiveColor::new(
            rgb_to_hsla([1.0, 1.0, 1.0], 0.80),
            rgb_to_hsla([0.16, 0.16, 0.18], 0.68),
        ),
        GlassMaterial::Tinted => {
            let rgb = custom_tint.unwrap_or([1.0, 1.0, 1.0]);
            AdaptiveColor::new(rgb_to_hsla(rgb, 1.0), rgb_to_hsla(rgb, 1.0))
        }
    }
}

#[derive(Clone, Copy)]
struct GroupRenderCtx {
    metrics: GroupMetrics,
    vertical: bool,
    ink: AdaptiveColor,
    disabled: bool,
    ctrl: GlassLayerController,
    hovered: Signal<bool>,
    pointer_pos: Signal<Point<Points>>,
}

fn render_group_entry(entry: GroupEntry, ctx: GroupRenderCtx) -> AnyElement {
    match entry {
        GroupEntry::Item(item) => render_group_item(
            item,
            ctx.metrics,
            ctx.ink,
            ctx.disabled,
            ctx.ctrl,
            ctx.hovered,
            ctx.pointer_pos,
        ),
        GroupEntry::Separator => toolbar_separator()
            .flex_shrink_0()
            .bg(ctx.ink)
            .opacity(0.2)
            .when(ctx.vertical, |s| s.mx(px(10.0)).my(px(2.0)).h(px(1.0)))
            .when(!ctx.vertical, |s| {
                s.mx(px(2.0)).w(px(1.0)).h(px(ctx.metrics.sep_h))
            })
            .into_element(),
        GroupEntry::Text(label) => view()
            .flex_row()
            .items_center()
            .justify_center()
            .h(px(ctx.metrics.item_h))
            .px(px(ctx.metrics.item_pad_x))
            .child(
                text(label)
                    .text_size(px(ctx.metrics.font))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(ctx.ink)
                    .opacity(0.7),
            )
            .into_element(),
        GroupEntry::Custom(el) => *el,
    }
}

fn group_surface_colors(
    material: GlassMaterial,
    custom_tint: Option<[f32; 3]>,
    text_override: Option<AdaptiveColor>,
) -> (AdaptiveColor, AdaptiveColor, AdaptiveColor) {
    let ink = text_override.unwrap_or_else(|| match material {
        GlassMaterial::Tinted => match custom_tint {
            Some(_) => AdaptiveColor::new(white(), white()),
            None => AdaptiveColor::new(rgb(0x171717), rgb(0x171717)),
        },
        GlassMaterial::Clear | GlassMaterial::Frosted => foreground(),
    });
    let bg_fallback = group_fallback_bg(material, custom_tint);
    let border_fallback = match material {
        GlassMaterial::Clear | GlassMaterial::Frosted => AdaptiveColor::new(
            rgb_to_hsla([0.0, 0.0, 0.0], 0.10),
            rgb_to_hsla([1.0, 1.0, 1.0], 0.16),
        ),
        GlassMaterial::Tinted => AdaptiveColor::new(
            rgb_to_hsla([0.0, 0.0, 0.0], 0.06),
            rgb_to_hsla([1.0, 1.0, 1.0], 0.10),
        ),
    };
    (ink, bg_fallback, border_fallback)
}

impl IntoElement for GlassButtonGroup {
    fn into_element(self) -> AnyElement {
        let metrics = group_metrics(self.size);
        let vertical = self.orientation == GlassGroupOrientation::Vertical;
        let (optics, initial_frost) = group_optics(self.material, vertical, self.tint);
        let ctrl = GlassLayerController::new(
            120.0,
            metrics.item_h + metrics.body_pad * 2.0,
            PAD_PT,
            initial_frost,
        );
        let ready = signal(false);
        let hovered = signal(false);
        let pointer_pos = signal(point(px(60.0), px(metrics.item_h * 0.5)));

        let material = self.material;
        let custom_tint = self.tint_rgb;
        let underlay = glass_underlay(
            ctrl,
            GlassUnderlayConfig {
                material,
                optics,
                pad: PAD_PT,
                render_scale: 1.0,
            },
            move || stage_rgb(dark()),
            move || {
                custom_tint.unwrap_or_else(|| match material {
                    GlassMaterial::Clear | GlassMaterial::Frosted => surface_rgb(dark()),
                    GlassMaterial::Tinted => [1.0, 1.0, 1.0],
                })
            },
            ready,
        );
        let (ink, bg_fallback, border_fallback) =
            group_surface_colors(material, custom_tint, self.text_color);
        let radius = if vertical {
            px(metrics.stacked_radius)
        } else {
            RADIUS_PILL
        };

        let disabled = self.disabled;
        let mut group = toolbar_group()
            .disabled(disabled)
            .when_some(self.accessibility_label, |g, l| g.accessibility_label(l))
            .when_some(self.test_id, |g, id| g.test_id(id))
            .relative()
            .flex_shrink_0()
            .when(vertical, |g| g.flex_col().items_stretch())
            .when(!vertical, |g| g.flex_row().items_center())
            .p(px(metrics.body_pad))
            .rounded(radius)
            .border(BORDER_HAIRLINE)
            .style_with(move |s| {
                if ready.get() {
                    s.bg(transparent_black()).border_color(transparent_black())
                } else {
                    s.bg(bg_fallback).border_color(border_fallback).shadow_sm()
                }
            })
            .on_layout(move |bounds: &Bounds<Points>| {
                ctrl.sync_layout(bounds);
                pointer_pos.set(point(
                    px(bounds.size.width.0 * 0.5),
                    px(bounds.size.height.0 * 0.5),
                ));
            })
            .on_mouse_enter(move |_: &MouseEvent| {
                if !disabled {
                    hovered.set(true);
                    ctrl.on_hover_enter();
                }
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                hovered.set(false);
                ctrl.on_hover_leave();
            })
            .on_mouse_move(move |e: &MouseEvent| {
                if !disabled {
                    pointer_pos.set(e.position);
                    ctrl.on_mouse_move(e.position);
                }
            })
            .child(underlay);

        let ctx = GroupRenderCtx {
            metrics,
            vertical,
            ink,
            disabled,
            ctrl,
            hovered,
            pointer_pos,
        };
        for entry in self.entries {
            group = group.child(render_group_entry(entry, ctx));
        }

        group.into_element()
    }
}

/// Multi-body toolbar bar spacing separate [`GlassButtonGroup`] clusters with shared roving focus.
pub struct GlassButtonGroupBar {
    orientation: GlassGroupOrientation,
    accessibility_label: Option<SharedString>,
    disabled: bool,
    test_id: Option<&'static str>,
    children: Vec<AnyElement>,
}

impl Default for GlassButtonGroupBar {
    fn default() -> Self {
        Self::new()
    }
}

impl GlassButtonGroupBar {
    /// Creates an empty horizontal toolbar bar.
    pub fn new() -> Self {
        Self {
            orientation: GlassGroupOrientation::Horizontal,
            accessibility_label: None,
            disabled: false,
            test_id: None,
            children: Vec::new(),
        }
    }

    /// Sets horizontal or vertical bar orientation.
    pub fn orientation(mut self, orientation: GlassGroupOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the accessible label for the toolbar.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Disables all items across every nested group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets a stable test identifier on the toolbar container.
    pub fn test_id(mut self, id: &'static str) -> Self {
        self.test_id = Some(id);
        self
    }

    /// Appends a [`GlassButtonGroup`] cluster to the bar.
    pub fn group(mut self, group: GlassButtonGroup) -> Self {
        self.children.push(group.into_element());
        self
    }

    /// Appends any custom cluster (such as an overflow menu trigger) to the bar.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_element());
        self
    }
}

impl IntoElement for GlassButtonGroupBar {
    fn into_element(self) -> AnyElement {
        let vertical = self.orientation == GlassGroupOrientation::Vertical;
        let mut bar = toolbar()
            .axis(self.orientation.to_axis())
            .disabled(self.disabled)
            .when_some(self.accessibility_label, |t, l| t.accessibility_label(l))
            .when_some(self.test_id, |t, id| t.test_id(id))
            .flex_shrink_0()
            .gap(px(8.0))
            .when(vertical, |t| t.flex_col().items_stretch())
            .when(!vertical, |t| t.flex_row().items_center());

        for child in self.children {
            bar = bar.child(child);
        }
        bar.into_element()
    }
}

/// Convenience constructor for [`GlassButtonGroup`].
pub fn glass_button_group() -> GlassButtonGroup {
    GlassButtonGroup::new()
}

/// Convenience constructor for [`GlassButtonGroupBar`].
pub fn glass_button_group_bar() -> GlassButtonGroupBar {
    GlassButtonGroupBar::new()
}
