//! Formal verification harnesses (`cargo kani -p taitide-shared`) for discrete pure kernels.

use crate::kernel::accordion::toggle_open_mask;
use crate::kernel::date_reel::{column_entry_value, year_column_index, year_span_count};
use crate::kernel::search::{SearchEvent, SearchKernel, SearchPhase, SearchState};
use crate::kernel::slide_to_confirm::{
    clamp_thumb_offset, compute_max_travel, should_confirm_drag, slide_progress,
};
use crate::kernel::slider::{quantize_slider_value, slider_fraction, thumb_left_pt};
use crate::kernel::toast::{BoundedToastKernel, toast_card_is_interactive};
use crate::ui::date_reel::{
    DateReelColumn, DateReelValue, HourCycle, days_in_month, spin_date_reel_column,
};

#[kani::proof]
fn proof_days_in_month_valid_range() {
    let year: i32 = kani::any();
    let month: u8 = kani::any();
    let days = days_in_month(year, month);
    assert!((28..=31).contains(&days));
}

#[kani::proof]
fn proof_date_reel_year_span_no_overflow() {
    let min_year: i32 = kani::any();
    let max_year: i32 = kani::any();
    let year: i32 = kani::any();
    let count = year_span_count(min_year, max_year);
    assert!(count >= 1);
    let lo = min_year.min(max_year);
    let idx = year_column_index(year, lo, count);
    assert!(idx < count);
    let _entry = column_entry_value(lo, idx as i64, 1);
}

#[kani::proof]
fn proof_spin_date_reel_column_no_overflow_and_valid() {
    let year: i32 = kani::any();
    let month: u8 = kani::any();
    let day: u8 = kani::any();
    let hour: u8 = kani::any();
    let minute: u8 = kani::any();
    let min_year: i32 = kani::any();
    let max_year: i32 = kani::any();
    let delta: isize = kani::any();
    let minute_step: u8 = kani::any();
    let col_idx: u8 = kani::any();
    kani::assume(col_idx < 6);
    let column = match col_idx {
        0 => DateReelColumn::Month,
        1 => DateReelColumn::Day,
        2 => DateReelColumn::Year,
        3 => DateReelColumn::Hour,
        4 => DateReelColumn::Minute,
        _ => DateReelColumn::DayPeriod,
    };
    let cycle = if kani::any() {
        HourCycle::Twelve
    } else {
        HourCycle::TwentyFour
    };
    let val = DateReelValue {
        year,
        month,
        day,
        hour,
        minute,
    };
    let out = spin_date_reel_column(val, column, delta, min_year, max_year, minute_step, cycle);
    assert!((1..=12).contains(&out.month));
    assert!(out.day >= 1 && out.day <= days_in_month(out.year, out.month));
    assert!(out.hour <= 23);
    assert!(out.minute <= 59);
}

#[kani::proof]
fn proof_slider_quantize_and_thumb_containment() {
    let raw_i: i16 = kani::any();
    let min_i: i16 = kani::any();
    let span_u: u16 = kani::any();
    let step_u: u8 = kani::any();
    kani::assume(span_u >= 1 && span_u <= 1000);
    kani::assume(min_i >= -500 && min_i <= 500);
    kani::assume(raw_i >= -1000 && raw_i <= 2000);
    let min = f64::from(min_i);
    let max = min + f64::from(span_u);
    let raw = f64::from(raw_i);
    let step = f64::from(step_u);

    let q = quantize_slider_value(raw, min, max, step);
    assert!(q.is_finite());
    assert!(q >= min && q <= max);

    let frac = slider_fraction(q, min, max);
    assert!(frac.is_finite());
    assert!((0.0..=1.0).contains(&frac));

    let track_u: u16 = kani::any();
    let thumb_u: u16 = kani::any();
    kani::assume(track_u >= 1 && track_u <= 1000);
    kani::assume(thumb_u >= 1 && thumb_u <= track_u);
    let track_w = f32::from(track_u);
    let thumb_w = f32::from(thumb_u);
    let left = thumb_left_pt(frac, track_w, thumb_w);
    assert!(left.is_finite());
    assert!(left >= 0.0);
    assert!(left + thumb_w <= track_w + 1e-3);
}

#[kani::proof]
fn proof_slide_thumb_containment_and_nan_guard() {
    let track_w: f32 = kani::any();
    let thumb_w: f32 = kani::any();
    let inset: f32 = kani::any();
    let raw_dx: f32 = kani::any();
    let max_travel = compute_max_travel(track_w, thumb_w, inset);
    assert!(max_travel.is_finite() && max_travel >= 0.0);

    let offset = clamp_thumb_offset(raw_dx, max_travel);
    assert!(offset.is_finite());
    assert!(offset >= 0.0 && offset <= max_travel);

    let p = slide_progress(offset, max_travel);
    assert!(p.is_finite());
    assert!((0.0..=1.0).contains(&p));

    assert_eq!(slide_progress(100.0, f32::NAN), 0.0);
    assert_eq!(slide_progress(f32::NAN, 100.0), 0.0);
    assert!(!should_confirm_drag(100.0, 900.0, f32::NAN, 0.9));
}

#[kani::proof]
#[kani::unwind(7)]
fn proof_accordion_single_and_collapsible_invariants() {
    let mut mask: u16 = 0;
    let collapsible: bool = kani::any();
    let mut step = 0_u8;
    while step < 5 {
        let target: u8 = kani::any();
        kani::assume(target < 8);
        let prev = mask;
        mask = toggle_open_mask(mask, target, false, collapsible);
        assert!(mask.count_ones() <= 1);
        if !collapsible && prev != 0 {
            assert!(mask.count_ones() == 1);
        }
        step += 1;
    }
}

#[kani::proof]
fn proof_search_stale_async_generation_rejected() {
    let mut state = SearchState::default();
    let _ = SearchKernel::transition(&mut state, SearchEvent::Focus);
    let _ = SearchKernel::transition(&mut state, SearchEvent::QueryChanged("n".to_owned()));
    let gen_first = state.query_gen;
    let _ = SearchKernel::transition(&mut state, SearchEvent::AsyncStarted { count: 1 });

    let branch: u8 = kani::any();
    kani::assume(branch < 3);
    match branch {
        0 => {
            let _ = SearchKernel::transition(&mut state, SearchEvent::ClearQuery);
        }
        1 => {
            let _ = SearchKernel::transition(&mut state, SearchEvent::DismissOutside);
        }
        _ => {
            let _ =
                SearchKernel::transition(&mut state, SearchEvent::QueryChanged("xyz".to_owned()));
        }
    }

    assert!(state.query_gen > gen_first);
    let stale = SearchKernel::transition(
        &mut state,
        SearchEvent::AsyncResolved {
            generation: gen_first,
        },
    );
    assert!(!stale.accept_async);
    if branch == 1 {
        assert_eq!(state.phase, SearchPhase::Dismissed);
        assert!(!state.is_active());
    }
}

#[kani::proof]
#[kani::unwind(5)]
fn proof_toast_kernel_capacity_uniqueness_and_expand_invariant() {
    let mut kernel: BoundedToastKernel<2> = BoundedToastKernel::new(360, 160, 2);
    let mut step = 0_u8;
    while step < 4 {
        let op: u8 = kani::any();
        kani::assume(op < 6);
        match op {
            0 => {
                let _ = kernel.push(Some(5000));
            }
            1 => {
                let _ = kernel.dismiss_newest();
            }
            2 => {
                let _ = kernel.dismiss_all();
            }
            3 => {
                kernel.toggle_expanded();
            }
            4 => {
                let dt_pick: u8 = kani::any();
                kani::assume(dt_pick < 3);
                let dt = match dt_pick {
                    0 => 360,
                    1 => 5000,
                    _ => 160,
                };
                let _ = kernel.advance(dt);
            }
            _ => {
                let exp: bool = kani::any();
                kernel.set_expanded(exp);
            }
        }
        assert!(kernel.total_mounted() <= 2);
        assert!(kernel.visible_active_count() <= kernel.max_visible());
        if kernel.is_expanded() {
            assert!(kernel.active_count() >= 2);
        }
        if !kernel.is_expanded() {
            assert!(toast_card_is_interactive(0, false));
            assert!(!toast_card_is_interactive(1, false));
        }
        step += 1;
    }
    assert!(kernel.has_unique_ids());
}
