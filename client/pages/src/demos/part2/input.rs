//! Hero demo `#15` (`input`): `Email` field with validation shake, rising error pill, and blue `Subscribe`.

use std::rc::Rc;

use nsh_core::prelude::*;
use taitide_shared::icons::{IconName, icon};
use taitide_shared::tokens;
use taitide_shared::ui::button::GlassButton;
use taitide_shared::ui::glass_layer::{GlassMaterial, GlassSize};
use taitide_shared::ui::input::{
    EmailValidationError, GlassInputSize, animate_follow_offset, glass_input, glass_input_error,
    validate_email,
};

use crate::demos::stage_grid::stage_grid;

#[derive(Clone)]
struct EmailFormState {
    email: Signal<String>,
    subscribed: Signal<bool>,
    invalid: Signal<bool>,
    error_kind: Signal<EmailValidationError>,
    shake_seq: Signal<u64>,
    is_wide: Signal<bool>,
    follow: AnimatedValue,
}

fn error_copy(kind: EmailValidationError) -> SharedString {
    match kind {
        EmailValidationError::Missing => "Enter your email address.".into(),
        EmailValidationError::Mismatch => "Enter a valid email address.".into(),
    }
}

fn subscribe_button(
    subscribed: Signal<bool>,
    follow: AnimatedValue,
    submit: Rc<dyn Fn()>,
) -> impl IntoElement {
    view().bind_translate_y(&follow).child(
        GlassButton::reactive(move || {
            if subscribed.get() {
                SharedString::from("Subscribed")
            } else {
                SharedString::from("Subscribe")
            }
        })
        .size(GlassSize::Lg)
        .material(GlassMaterial::Tinted)
        .tint_rgb(tokens::hex_rgb(0x007aff))
        .pull(false)
        .test_id("demo-input-subscribe")
        .on_press(move || submit()),
    )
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
                        .top(px(-32.0))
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
                            if email.get_untracked() != next {
                                email.set(next);
                                subscribed.set(false);
                                invalid.set(false);
                            }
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
        error_kind: signal(EmailValidationError::Missing),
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
                .max_w(move || if is_wide.get() { px(448.0) } else { px(280.0) })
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
