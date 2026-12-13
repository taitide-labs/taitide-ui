//! Hero demo `#15` (`input`): `Email` field with validation shake, rising error pill, and blue `Subscribe`.

use std::rc::Rc;

use nsh_core::prelude::*;
use taitide_shared::icons::{IconName, icon};
use taitide_shared::tokens;
use taitide_shared::ui::button::glass_button;
use taitide_shared::ui::glass_layer::{GlassMaterial, GlassSize};
use taitide_shared::ui::input::{
    GlassInputSize, animate_follow_offset, glass_input, glass_input_error,
};

use crate::demos::stage_grid::stage_grid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EmailError {
    Missing,
    Mismatch,
}

#[derive(Clone)]
struct EmailFormState {
    email: Signal<String>,
    subscribed: Signal<bool>,
    invalid: Signal<bool>,
    error_kind: Signal<EmailError>,
    shake_seq: Signal<u64>,
    is_wide: Signal<bool>,
    follow: AnimatedValue,
}

fn validate_email(raw: &str) -> Result<(), EmailError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(EmailError::Missing);
    }
    let Some((local, domain)) = trimmed.split_once('@') else {
        return Err(EmailError::Mismatch);
    };
    let valid = !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && !trimmed.contains(char::is_whitespace)
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.');
    if valid {
        Ok(())
    } else {
        Err(EmailError::Mismatch)
    }
}

fn error_copy(kind: EmailError) -> SharedString {
    match kind {
        EmailError::Missing => "Enter your email address.".into(),
        EmailError::Mismatch => "Enter a valid email address.".into(),
    }
}

fn subscribe_button(
    subscribed: Signal<bool>,
    follow: AnimatedValue,
    submit: Rc<dyn Fn()>,
) -> impl IntoElement {
    view().bind_translate_y(&follow).child(dynamic(move || {
        let blue_hex = if dark() { 0x0a84ff } else { 0x007aff };
        let submit = Rc::clone(&submit);
        glass_button(if subscribed.get() {
            "Subscribed"
        } else {
            "Subscribe"
        })
        .size(GlassSize::Lg)
        .material(GlassMaterial::Tinted)
        .tint_rgb(tokens::hex_rgb(blue_hex))
        .test_id("demo-input-subscribe")
        .on_press(move || submit())
    }))
}

fn email_field_box(state: &EmailFormState, submit: Rc<dyn Fn()>) -> impl IntoElement {
    let email = state.email;
    let subscribed = state.subscribed;
    let invalid = state.invalid;
    let error_kind = state.error_kind;
    let shake_seq = state.shake_seq;
    let is_wide = state.is_wide;
    let follow = state.follow;

    view()
        .relative()
        .style_with(move |s| {
            if is_wide.get() {
                s.flex_1().min_w(px(0.0))
            } else {
                s.w_full()
            }
        })
        .child(stage_grid(13, 7, 40.0, 0.0))
        .child(
            view()
                .relative()
                .w_full()
                .flex_col()
                .child(
                    view()
                        .absolute()
                        .bottom(px(56.0))
                        .left(px(0.0))
                        .px(px(16.0))
                        .child(
                            tokens::text_body_sm(text("Email"))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(tokens::foreground),
                        ),
                )
                .child(
                    glass_input()
                        .size(GlassInputSize::Lg)
                        .placeholder("you@example.com")
                        .accessibility_label("Email")
                        .clearable(false)
                        .keyboard_type(KeyboardType::Email)
                        .return_key_type(ReturnKeyType::Done)
                        .start(icon(IconName::Mail, 16.0).text_color(tokens::muted_foreground))
                        .value(email)
                        .invalid(invalid)
                        .shake_seq(shake_seq)
                        .on_change(move |next| {
                            email.set(next);
                            subscribed.set(false);
                            invalid.set(false);
                        })
                        .on_submit(move |_| submit()),
                )
                .child(
                    glass_input_error(move || error_copy(error_kind.get()))
                        .shown(invalid)
                        .trigger_seq(shake_seq)
                        .on_shown_change(move |shown| {
                            let target = shown && !is_wide.get_untracked();
                            animate_follow_offset(&follow, target);
                        }),
                ),
        )
}

#[component]
fn InputDemo() -> impl IntoElement {
    let state = EmailFormState {
        email: signal(String::new()),
        subscribed: signal(false),
        invalid: signal(false),
        error_kind: signal(EmailError::Missing),
        shake_seq: signal(0_u64),
        is_wide: signal(false),
        follow: animated_value(0.0),
    };

    let submit: Rc<dyn Fn()> = {
        let s = state.clone();
        Rc::new(move || match validate_email(&s.email.get_untracked()) {
            Ok(()) => {
                s.invalid.set(false);
                s.subscribed.set(true);
            }
            Err(kind) => {
                s.subscribed.set(false);
                s.error_kind.set(kind);
                s.invalid.set(true);
                s.shake_seq.update(|n| *n = n.wrapping_add(1));
            }
        })
    };

    let field_box = email_field_box(&state, Rc::clone(&submit));
    let is_wide = state.is_wide;
    let follow = state.follow;
    let follow_layout = state.follow;

    view()
        .relative()
        .w_full()
        .min_h(px(300.0))
        .items_center()
        .justify_center()
        .on_layout(move |bounds: &Bounds<Points>| {
            let wide = bounds.size.width.0 >= 448.0;
            if is_wide.get_untracked() != wide {
                is_wide.set(wide);
                if wide {
                    animate_follow_offset(&follow_layout, false);
                }
            }
        })
        .child(
            view()
                .w_full()
                .max_w(px(448.0))
                .gap(px(8.0))
                .items_center()
                .style_with(move |s| {
                    if is_wide.get() {
                        s.flex_row()
                    } else {
                        s.flex_col()
                    }
                })
                .child(field_box)
                .child(subscribe_button(state.subscribed, follow, submit)),
        )
}

/// Renders the live `Input` hero stage.
pub fn render() -> AnyElement {
    input_demo().into_element()
}
