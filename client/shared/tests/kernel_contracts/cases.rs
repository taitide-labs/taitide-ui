use nsh_core::prelude::SharedString;
use taitide_shared::kernel::accordion::{
    AccordionEvent, AccordionKernel, AccordionRules, find_neighbor_key, toggle_open_keys,
    toggle_open_mask,
};
use taitide_shared::kernel::date_reel::{column_entry_value, year_column_index, year_span_count};
use taitide_shared::kernel::search::{
    SearchEvent, SearchKernel, SearchPhase, SearchState, droplet_fit_count,
};
use taitide_shared::kernel::slide_to_confirm::{
    SlideConfirmConfig, SlideConfirmEffect, SlideConfirmEvent, SlideConfirmKernel,
    SlideConfirmPhase, SlideConfirmState, clamp_thumb_offset, compute_max_travel,
    should_confirm_drag, slide_progress,
};
use taitide_shared::kernel::slider::{
    SLIDER_LENS_HALF, SLIDER_PRESS_LEAD_DU, SLIDER_REST_HALF, quantize_slider_value,
    slider_center_x_du, slider_fraction, thumb_left_pt,
};
use taitide_shared::kernel::toast::{
    MAX_TOAST_SLOTS, ToastKernel, ToastSlotStatus, toast_card_is_interactive,
};
use taitide_shared::tokens::rgb_to_oklab;
use taitide_shared::ui::accordion::apply_accordion_toggle;
use taitide_shared::ui::input::{EmailValidationError, validate_email};

#[test]
fn rgb_to_oklab_matches_ottosson_reference_channels() {
    let cases = [
        ([0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
        ([1.0, 1.0, 1.0], [1.0, 0.0, 0.0]),
        ([1.0, 0.0, 0.0], [0.627_955, 0.224_863, 0.125_846]),
        ([0.0, 1.0, 0.0], [0.866_44, -0.233_887, 0.179_498]),
        ([0.0, 0.0, 1.0], [0.452_014, -0.032_457, -0.311_528]),
    ];
    for (srgb, expected) in cases {
        let actual = rgb_to_oklab(srgb);
        for (a, e) in actual.iter().zip(expected.iter()) {
            assert!(
                (a - e).abs() < 2e-3,
                "srgb={srgb:?} actual={actual:?} expected={expected:?}"
            );
        }
    }
}

#[test]
fn validate_email_rejects_every_malformed_clause() {
    assert_eq!(validate_email(""), Err(EmailValidationError::Missing));
    assert_eq!(
        validate_email("   \t\n"),
        Err(EmailValidationError::Missing)
    );

    let invalid = [
        "plain",
        "@example.com",
        "alice@",
        "a@b@c.com",
        "alice bob@example.com",
        "alice@localhost",
        "alice@.example.com",
        "alice@example.com.",
    ];
    for addr in invalid {
        assert_eq!(
            validate_email(addr),
            Err(EmailValidationError::Mismatch),
            "expected Mismatch for `{addr}`"
        );
    }

    assert_eq!(validate_email("alice@example.com"), Ok(()));
    assert_eq!(validate_email("  alice+tag@sub.example.io  "), Ok(()));
}

#[test]
fn accordion_toggle_and_kernel_preserve_exact_keys() {
    let empty: Vec<SharedString> = Vec::new();
    let opened = apply_accordion_toggle(&empty, "first", false, true);
    assert_eq!(opened, vec![SharedString::from("first")]);

    let collapsed = apply_accordion_toggle(&opened, "first", false, true);
    assert!(collapsed.is_empty());

    let locked = apply_accordion_toggle(&opened, "first", false, false);
    assert_eq!(locked, vec![SharedString::from("first")]);

    let replaced = apply_accordion_toggle(&opened, "second", false, true);
    assert_eq!(replaced, vec![SharedString::from("second")]);

    let multi = apply_accordion_toggle(&opened, "second", true, true);
    assert_eq!(
        multi,
        vec![SharedString::from("first"), SharedString::from("second")]
    );
    let multi_drop = apply_accordion_toggle(&multi, "first", true, true);
    assert_eq!(multi_drop, vec![SharedString::from("second")]);

    let items = vec![
        ("a".to_owned(), false),
        ("b".to_owned(), true),
        ("c".to_owned(), false),
    ];
    assert_eq!(
        find_neighbor_key(&items, &["a".to_owned()], 1),
        Some("c".to_owned())
    );
    assert_eq!(find_neighbor_key(&items, &["a".to_owned()], -1), None);

    let rules = AccordionRules::default();
    let t1 = AccordionKernel::transition(&[], AccordionEvent::Toggle("a".to_owned()), rules);
    assert!(t1.changed);
    assert_eq!(t1.open, vec!["a".to_owned()]);
    let t2 = AccordionKernel::transition(&t1.open, AccordionEvent::CollapseAll, rules);
    assert!(t2.changed);
    assert!(t2.open.is_empty());

    let locked_rules = AccordionRules {
        collapsible: false,
        ..rules
    };
    let t3 = AccordionKernel::transition(&t1.open, AccordionEvent::CollapseAll, locked_rules);
    assert!(!t3.changed);
    assert_eq!(t3.open, vec!["a".to_owned()]);

    let disabled_rules = AccordionRules {
        disabled: true,
        ..rules
    };
    let t4 = AccordionKernel::transition(
        &t1.open,
        AccordionEvent::Toggle("b".to_owned()),
        disabled_rules,
    );
    assert!(!t4.changed);
    assert_eq!(t4.open, vec!["a".to_owned()]);

    assert_eq!(
        toggle_open_keys(&["a".to_owned()], "a", false, true),
        Vec::<String>::new()
    );
    assert_eq!(toggle_open_mask(0, 2, false, true), 0b100);
    assert_eq!(toggle_open_mask(0b100, 2, false, true), 0);
    assert_eq!(toggle_open_mask(0b100, 2, false, false), 0b100);
    assert_eq!(toggle_open_mask(0b100, 16, false, true), 0b100);
}

#[test]
fn slider_fraction_and_quantization_are_exact() {
    assert!((slider_fraction(25.0, 0.0, 100.0) - 0.25).abs() < 1e-9);
    assert!((slider_fraction(50.0, 10.0, 90.0) - 0.5).abs() < 1e-9);
    assert!((slider_fraction(-10.0, 0.0, 100.0) - 0.0).abs() < 1e-9);
    assert!((slider_fraction(200.0, 0.0, 100.0) - 1.0).abs() < 1e-9);
    assert_eq!(slider_fraction(f64::NAN, 0.0, 100.0), 0.0);
    assert_eq!(slider_fraction(50.0, f64::NAN, 100.0), 0.0);
    assert_eq!(slider_fraction(50.0, 0.0, f64::INFINITY), 0.0);
    assert_eq!(slider_fraction(50.0, 100.0, 100.0), 0.0);
    assert_eq!(slider_fraction(50.0, 100.0, 0.0), 0.0);
    let huge = slider_fraction(0.0, f64::MIN, f64::MAX);
    assert!((huge - 0.5).abs() < 1e-6);

    assert!((quantize_slider_value(23.0, 0.0, 100.0, 10.0) - 20.0).abs() < 1e-9);
    assert!((quantize_slider_value(27.0, 0.0, 100.0, 10.0) - 30.0).abs() < 1e-9);
    assert!((quantize_slider_value(27.4, 0.0, 100.0, 0.0) - 27.4).abs() < 1e-9);
    assert!((quantize_slider_value(27.4, 0.0, 100.0, -5.0) - 27.4).abs() < 1e-9);
    assert!((quantize_slider_value(27.4, 0.0, 100.0, f64::NAN) - 27.4).abs() < 1e-9);
    assert_eq!(quantize_slider_value(50.0, f64::NAN, 100.0, 1.0), 0.0);
    assert_eq!(quantize_slider_value(50.0, 0.0, f64::NAN, 1.0), 0.0);
    assert!((quantize_slider_value(35.0, 100.0, 0.0, 10.0) - 40.0).abs() < 1e-9);
}

#[test]
fn slider_thumb_containment_and_lens_center_are_exact() {
    assert_eq!(thumb_left_pt(0.0, 253.0, 50.0), 0.0);
    assert!((thumb_left_pt(0.5, 253.0, 50.0) - 101.5).abs() < 1e-4);
    assert!((thumb_left_pt(1.0, 253.0, 50.0) - 203.0).abs() < 1e-4);
    assert!((thumb_left_pt(2.0, 253.0, 50.0) - 203.0).abs() < 1e-4);
    assert_eq!(thumb_left_pt(1.0, 40.0, 50.0), 0.0);
    assert_eq!(thumb_left_pt(f64::NAN, 253.0, 50.0), 0.0);

    let unit = 0.375_f32;
    let pad = 36.0_f32;
    let track = 240.0_f32;
    let length_du = track / unit;
    let pad_du = pad / unit;
    assert!(
        (slider_center_x_du(0.0, track, unit, false, pad) - (pad_du + SLIDER_REST_HALF.0)).abs()
            < 1e-3
    );
    assert!(
        (slider_center_x_du(0.5, track, unit, false, pad) - (pad_du + 0.5 * length_du)).abs()
            < 1e-3
    );
    assert!(
        (slider_center_x_du(1.0, track, unit, false, pad)
            - (pad_du + length_du - SLIDER_REST_HALF.0))
            .abs()
            < 1e-3
    );

    let pressed_inset = SLIDER_LENS_HALF.0 * (1.0 - 0.44);
    assert!(
        (slider_center_x_du(0.0, track, unit, true, pad) - (pad_du + pressed_inset)).abs() < 1e-3
    );
    assert!(
        (slider_center_x_du(0.5, track, unit, true, pad)
            - (pad_du + 0.5 * length_du - SLIDER_PRESS_LEAD_DU))
            .abs()
            < 1e-3
    );
    assert!(
        (slider_center_x_du(1.0, track, unit, true, pad) - (pad_du + length_du - pressed_inset))
            .abs()
            < 1e-3
    );
}

#[test]
fn slide_to_confirm_geometry_and_progress_clamp_strictly() {
    assert_eq!(compute_max_travel(288.0, 40.0, 4.0), 240.0);
    assert_eq!(compute_max_travel(40.0, 40.0, 4.0), 0.0);
    assert_eq!(compute_max_travel(f32::NAN, 40.0, 4.0), 0.0);

    assert_eq!(clamp_thumb_offset(-999.0, 240.0), 0.0);
    assert_eq!(clamp_thumb_offset(120.0, 240.0), 120.0);
    assert_eq!(clamp_thumb_offset(9999.0, 240.0), 240.0);
    assert_eq!(clamp_thumb_offset(f32::NAN, 240.0), 0.0);
    assert_eq!(clamp_thumb_offset(100.0, f32::NAN), 0.0);

    assert_eq!(slide_progress(100.0, f32::NAN), 0.0);
    assert_eq!(slide_progress(f32::NAN, 240.0), 0.0);
    assert_eq!(slide_progress(100.0, 0.0), 0.0);
    assert!((slide_progress(120.0, 240.0) - 0.5).abs() < 1e-6);

    assert!(!should_confirm_drag(100.0, 0.0, f32::NAN, 0.9));
    assert!(should_confirm_drag(130.0, 650.0, 240.0, 0.9));
    assert!(!should_confirm_drag(100.0, 650.0, 240.0, 0.9));
}

#[test]
fn slide_to_confirm_kernel_handles_full_lifecycle() {
    let cfg = SlideConfirmConfig {
        threshold: 0.9,
        duration_ms: 400,
        reset_after_ms: 1200,
        disabled: false,
    };
    let s0 = SlideConfirmState::new(288.0, 40.0, 4.0);
    let t_move =
        SlideConfirmKernel::transition(s0, SlideConfirmEvent::DragMove { raw_dx: 999.0 }, cfg);
    assert_eq!(t_move.state.thumb_offset_x, 240.0);

    let t_cancel = SlideConfirmKernel::transition(
        t_move.state,
        SlideConfirmEvent::DragEnd {
            raw_dx: 240.0,
            velocity_x: 0.0,
            cancelled: true,
        },
        cfg,
    );
    assert_eq!(t_cancel.state.phase, SlideConfirmPhase::Idle);
    assert_eq!(t_cancel.effects, vec![SlideConfirmEffect::SnapHome]);

    let t_confirm = SlideConfirmKernel::transition(s0, SlideConfirmEvent::Activate, cfg);
    assert_eq!(t_confirm.state.phase, SlideConfirmPhase::Pending);
    let run_id = t_confirm.state.run_id;

    let t_stale = SlideConfirmKernel::transition(
        t_confirm.state,
        SlideConfirmEvent::PendingElapsed { run_id: run_id + 1 },
        cfg,
    );
    assert_eq!(t_stale.state.phase, SlideConfirmPhase::Pending);

    let t_success = SlideConfirmKernel::transition(
        t_confirm.state,
        SlideConfirmEvent::PendingElapsed { run_id },
        cfg,
    );
    assert_eq!(t_success.state.phase, SlideConfirmPhase::Success);
    assert!(
        t_success
            .effects
            .contains(&SlideConfirmEffect::NotifyConfirm)
    );

    let t_reset = SlideConfirmKernel::transition(
        t_success.state,
        SlideConfirmEvent::ResetElapsed { run_id },
        cfg,
    );
    assert_eq!(t_reset.state.phase, SlideConfirmPhase::Idle);
    assert_eq!(t_reset.state.thumb_offset_x, 0.0);
    assert!(t_reset.effects.contains(&SlideConfirmEffect::NotifyReset));
}

#[test]
fn search_kernel_enforces_monotonic_gen_clear_and_droplet_fit() {
    assert_eq!(droplet_fit_count(276.0, 4), 4);
    assert_eq!(droplet_fit_count(200.0, 4), 2);
    assert_eq!(droplet_fit_count(120.0, 4), 0);
    assert_eq!(droplet_fit_count(300.0, 1), 0);
    assert_eq!(droplet_fit_count(f32::NAN, 4), 0);

    let mut st = SearchState::new(None);
    SearchKernel::transition(&mut st, SearchEvent::Focus);
    SearchKernel::transition(&mut st, SearchEvent::RestElapsed);
    assert_eq!(st.phase, SearchPhase::FocusedDroplets);
    assert!(st.droplets_apart(4));

    let o1 = SearchKernel::transition(&mut st, SearchEvent::QueryChanged("note".to_owned()));
    assert!(o1.clear_remote && o1.trigger_async);
    let gen1 = st.query_gen;
    SearchKernel::transition(&mut st, SearchEvent::AsyncStarted { count: 1 });

    let o2 = SearchKernel::transition(&mut st, SearchEvent::QueryChanged("notes".to_owned()));
    assert!(o2.trigger_async);
    let gen2 = st.query_gen;
    assert!(gen2 > gen1);

    let stale = SearchKernel::transition(&mut st, SearchEvent::AsyncResolved { generation: gen1 });
    assert!(!stale.accept_async);

    SearchKernel::transition(&mut st, SearchEvent::AsyncStarted { count: 1 });
    let fresh = SearchKernel::transition(&mut st, SearchEvent::AsyncResolved { generation: gen2 });
    assert!(fresh.accept_async);
    assert_eq!(st.pending_async, 0);

    let cleared = SearchKernel::transition(&mut st, SearchEvent::QueryChanged(String::new()));
    assert!(cleared.clear_remote);
    assert!(!st.is_active());
    assert!(st.query_gen > gen2);

    let stale_after_clear =
        SearchKernel::transition(&mut st, SearchEvent::AsyncResolved { generation: gen2 });
    assert!(!stale_after_clear.accept_async);

    SearchKernel::transition(&mut st, SearchEvent::QueryChanged("mail".to_owned()));
    let dismissed = SearchKernel::transition(&mut st, SearchEvent::DismissOutside);
    assert!(dismissed.clear_remote);
    assert_eq!(st.phase, SearchPhase::Dismissed);
    assert!(!st.is_panel_open(true));
}

#[test]
fn toast_and_date_reel_kernels_preserve_capacity_and_overflow_safety() {
    assert!(toast_card_is_interactive(0, false));
    assert!(!toast_card_is_interactive(1, false));
    assert!(toast_card_is_interactive(2, true));

    let mut k = ToastKernel::new(360, 160, 4);
    for _ in 0..(MAX_TOAST_SLOTS + 4) {
        let _ = k.push(Some(5000));
    }
    assert_eq!(k.total_mounted(), MAX_TOAST_SLOTS);
    assert!(k.has_unique_ids());
    assert_eq!(k.visible_active_count(), 4);

    k.set_expanded(true);
    assert!(k.is_expanded());
    assert!(k.advance(400));
    assert_eq!(k.visible_slots(4).len(), 4);
    assert!(!k.advance(10_000));
    assert_eq!(k.active_count(), MAX_TOAST_SLOTS);

    k.toggle_expanded();
    assert!(!k.is_expanded());
    assert!(k.advance(5000));
    assert!(
        k.visible_slots(16)
            .iter()
            .all(|slot| slot.status == ToastSlotStatus::Ending)
    );
    assert!(k.advance(160));
    assert_eq!(k.total_mounted(), 0);

    assert_eq!(year_span_count(2020, 2030), 11);
    assert_eq!(year_span_count(2030, 2020), 11);
    assert_eq!(year_span_count(i32::MIN, i32::MAX), 4_294_967_296);
    assert_eq!(year_column_index(2026, 2020, 11), 6);
    assert_eq!(year_column_index(i32::MAX, i32::MIN, 100), 99);
    assert_eq!(column_entry_value(i32::MAX, 5, 1), i32::MAX);
    assert_eq!(column_entry_value(i32::MIN, -5, 1), i32::MIN);
}
