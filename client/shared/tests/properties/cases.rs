//! Property-based tests (`proptest`) and formal static contracts for `taitide-shared`.

use std::collections::HashSet;
use std::time::{Duration, UNIX_EPOCH};

use nsh_base::{ToastManager, ToastMotion, ToastOptions, ToastTransitionStatus};
use nsh_core::prelude::{SharedString, Spring};
use nsh_core::shader::{MAX_UNIFORM_BYTES, Shader, UniformType};
use nsh_core::svg::drawing;
use nsh_core::time::Clock;
use proptest::prelude::*;
use taitide_shared::icons::{BrandMark, IconName, brand_markup, stroke_svg_markup};
use taitide_shared::motion::{rubber_band, spring_omega_zeta};
use taitide_shared::shaders::ALL_SHADER_ASSETS;
use taitide_shared::tokens::{
    background_rgb, control_surface_rgb, foreground_rgb, relative_luminance, rgb_to_oklab,
    stage_rgb, surface_rgb,
};
use taitide_shared::ui::accordion::apply_accordion_toggle;
use taitide_shared::ui::date_reel::{
    DateReelColumn, DateReelValue, GlassDateReelMode, HourCycle, days_in_month,
    spin_date_reel_column,
};
use taitide_shared::ui::glass_layer::GlassBoxGeometry;
use taitide_shared::ui::input::{EmailValidationError, validate_email};
use taitide_shared::ui::slide_to_confirm::{should_confirm_drag, slide_progress};
use taitide_shared::ui::slider::{quantize_slider_value, slider_fraction};

fn spring_value(spring: Spring, initial: f32, target: f32, ms: f32) -> f32 {
    initial + (target - initial) * spring.progress(ms)
}

fn has_fwidth_in_conditional(source: &str) -> bool {
    let mut branch_depth: usize = 0;
    for raw_line in source.lines() {
        let line = raw_line.trim();
        let opens_branch = line.starts_with("if ")
            || line.starts_with("if(")
            || line.starts_with("else")
            || line.starts_with("switch ")
            || line.starts_with("switch(");
        if opens_branch && line.contains('{') {
            branch_depth = branch_depth.saturating_add(1);
        }
        if branch_depth > 0 && line.contains("fwidth(") {
            return true;
        }
        if branch_depth > 0 && line.starts_with('}') && !opens_branch {
            branch_depth = branch_depth.saturating_sub(1);
        }
    }
    false
}

fn verify_icon_variant_in_all(variant: IconName) -> bool {
    match variant {
        IconName::Play
        | IconName::Pause
        | IconName::ArrowRight
        | IconName::ArrowLeft
        | IconName::ArrowUp
        | IconName::ArrowUpRight
        | IconName::ChevronDown
        | IconName::ChevronRight
        | IconName::ChevronUp
        | IconName::Check
        | IconName::Copy
        | IconName::FileText
        | IconName::Sun
        | IconName::Moon
        | IconName::RefreshCw
        | IconName::Clock
        | IconName::AlarmClock
        | IconName::Cloud
        | IconName::MapPin
        | IconName::BrightnessLow
        | IconName::BrightnessHigh
        | IconName::MoreHorizontal
        | IconName::Archive
        | IconName::Flag
        | IconName::Bell
        | IconName::Search
        | IconName::Mail
        | IconName::Lock
        | IconName::X
        | IconName::Plus
        | IconName::Minus
        | IconName::Share
        | IconName::Download
        | IconName::Folder
        | IconName::Trash
        | IconName::Sparkles
        | IconName::Edit
        | IconName::CopyPlus
        | IconName::Bookmark
        | IconName::Eye
        | IconName::BellOff
        | IconName::Tag
        | IconName::Menu => IconName::ALL.contains(&variant),
    }
}

fn verify_brand_variant_in_all(variant: BrandMark) -> bool {
    match variant {
        BrandMark::Wordmark
        | BrandMark::Logo
        | BrandMark::GitHub
        | BrandMark::ThriveOnDev
        | BrandMark::React
        | BrandMark::Vue
        | BrandMark::Svelte
        | BrandMark::Solid
        | BrandMark::Angular => BrandMark::ALL.contains(&variant),
    }
}

#[derive(Debug, Clone, Copy)]
enum ToastCmd {
    Push { timeout_ms: Option<u64> },
    Dismiss { target_slot: usize },
    Advance { dt_ms: u64 },
    SetPaused(bool),
}

fn toast_cmd_strategy() -> impl Strategy<Value = ToastCmd> {
    prop_oneof![
        prop_oneof![
            Just(Some(1000_u64)),
            Just(Some(3000_u64)),
            Just(Some(5000_u64)),
            Just(None),
        ]
        .prop_map(|timeout_ms| ToastCmd::Push { timeout_ms }),
        (0_usize..16).prop_map(|target_slot| ToastCmd::Dismiss { target_slot }),
        (50_u64..=2500).prop_map(|dt_ms| ToastCmd::Advance { dt_ms }),
        any::<bool>().prop_map(ToastCmd::SetPaused),
    ]
}

fn date_column_strategy() -> impl Strategy<Value = DateReelColumn> {
    prop_oneof![
        Just(DateReelColumn::Month),
        Just(DateReelColumn::Day),
        Just(DateReelColumn::Year),
        Just(DateReelColumn::Hour),
        Just(DateReelColumn::Minute),
        Just(DateReelColumn::DayPeriod),
    ]
}

proptest! {
    #[test]
    fn spring_physics_is_finite_with_rest_fixed_point(
        stiffness in 1.0_f32..2000.0,
        zeta in 0.25_f32..3.0,
        mass in 0.1_f32..10.0,
        initial in -1000.0_f32..1000.0,
        target in -1000.0_f32..1000.0,
        dt_ms in 0.0_f32..5000.0,
    ) {
        let mut spring = Spring::from_stiffness(stiffness);
        spring.mass = mass;
        let spring = spring.damping_ratio(zeta);

        let v = spring_value(spring, initial, target, dt_ms);
        prop_assert!(v.is_finite(), "spring value must be finite: {v}");
        prop_assert!(spring.settle_ms().is_finite());

        let rest_fixed = spring_value(spring, target, target, dt_ms);
        prop_assert!((rest_fixed - target).abs() <= 1e-4);

        let at_zero = spring_value(spring, initial, target, 0.0);
        prop_assert!((at_zero - initial).abs() <= 1e-4);
    }

    #[test]
    fn critically_and_overdamped_springs_converge_monotonically(
        omega in 4.0_f32..60.0,
        zeta in 1.0_f32..2.5,
        initial in -500.0_f32..500.0,
        delta in -500.0_f32..500.0,
    ) {
        let target = initial + delta;
        let spring = spring_omega_zeta(omega, zeta);
        let settle = spring.settle_ms();
        prop_assert!(settle > 0.0 && settle.is_finite());

        let mut prev_p = 0.0_f32;
        for step in 1..=20 {
            let t = settle * (step as f32 / 20.0);
            let p = spring.progress(t);
            prop_assert!(p.is_finite());
            prop_assert!(p + 1e-4 >= prev_p, "non-monotonic progress: {prev_p} -> {p}");
            prop_assert!(p <= 1.001, "overdamped spring overshot: {p}");
            prev_p = p;
        }
        let final_v = spring_value(spring, initial, target, settle * 1.25);
        let tol = 0.01 * delta.abs().max(1.0);
        prop_assert!((final_v - target).abs() <= tol);
    }

    #[test]
    fn underdamped_springs_have_bounded_energy_and_settle(
        omega in 5.0_f32..60.0,
        zeta in 0.30_f32..0.98,
        initial in -200.0_f32..200.0,
        delta in -200.0_f32..200.0,
    ) {
        let target = initial + delta;
        let spring = spring_omega_zeta(omega, zeta);
        let settle = spring.settle_ms();
        prop_assert!(settle > 0.0 && settle.is_finite());

        for step in 0..=40 {
            let t = settle * (step as f32 / 40.0);
            let p = spring.progress(t);
            prop_assert!(p.is_finite());
            prop_assert!((-0.5..=2.0).contains(&p), "unbounded overshoot {p}");
        }
        let settled_v = spring_value(spring, initial, target, settle * 1.5);
        let tol = 0.015 * delta.abs().max(1.0);
        prop_assert!((settled_v - target).abs() <= tol);
    }

    #[test]
    fn rubber_band_is_odd_monotonic_and_strictly_bounded(
        offset_a in 0.0_f32..1000.0,
        gap in 0.0_f32..1000.0,
        limit in 1.0_f32..500.0,
        resistance in 0.05_f32..5.0,
    ) {
        let offset_b = offset_a + gap;
        let a = rubber_band(offset_a, limit, resistance);
        let b = rubber_band(offset_b, limit, resistance);
        prop_assert!(a.is_finite() && b.is_finite());
        prop_assert!(a >= 0.0 && a <= b + 1e-4 && b < limit + 1e-4);
        let neg = rubber_band(-offset_b, limit, resistance);
        prop_assert!((neg + b).abs() <= 1e-4);
    }

    #[test]
    fn optical_geometry_and_contrast_invariants_hold(
        width in -100.0_f32..4000.0,
        height in -100.0_f32..4000.0,
        radius in -50.0_f32..600.0,
        scale in 0.1_f32..5.0,
        is_dark in any::<bool>(),
    ) {
        let geom = GlassBoxGeometry::from_box(width, height, radius, scale);
        prop_assert!(geom.half_w.is_finite() && geom.half_w > 0.0);
        prop_assert!(geom.half_h.is_finite() && geom.half_h > 0.0);
        prop_assert!(geom.unit.is_finite() && geom.unit >= 0.05);
        prop_assert!(geom.radius.is_finite() && geom.radius >= 0.0);
        prop_assert!(geom.radius <= geom.half_w.min(geom.half_h) + 1e-5);

        let bg_lum = relative_luminance(background_rgb(is_dark));
        let surface_lum = relative_luminance(surface_rgb(is_dark));
        let stage_lum = relative_luminance(stage_rgb(is_dark));
        let ctrl_lum = relative_luminance(control_surface_rgb(is_dark));
        let fg_lum = relative_luminance(foreground_rgb(is_dark));

        if is_dark {
            prop_assert!(surface_lum < 0.35);
            prop_assert!(stage_lum < 0.35);
            prop_assert!(bg_lum < 0.35);
            prop_assert!(ctrl_lum < 0.35);
        } else {
            prop_assert!(surface_lum > 0.80);
            prop_assert!(stage_lum > 0.80);
            prop_assert!(bg_lum > 0.80);
        }

        prop_assert!((fg_lum - surface_lum).abs() >= 0.35);
        prop_assert!((fg_lum - stage_lum).abs() >= 0.35);
        prop_assert!((fg_lum - bg_lum).abs() >= 0.35);

        let [fg_ok_l, _, _] = rgb_to_oklab(foreground_rgb(is_dark));
        let [bg_ok_l, _, _] = rgb_to_oklab(surface_rgb(is_dark));
        prop_assert!((fg_ok_l - bg_ok_l).abs() >= 0.35);
    }

    #[test]
    fn slider_quantization_is_clamped_idempotent_and_monotonic(
        min in -500.0_f64..500.0,
        span in 1.0_f64..1000.0,
        step in 0.25_f64..50.0,
        raw_a in -1000.0_f64..2000.0,
        raw_b in -1000.0_f64..2000.0,
    ) {
        let max = min + span;
        let (lo_raw, hi_raw) = if raw_a <= raw_b { (raw_a, raw_b) } else { (raw_b, raw_a) };

        let q_lo = quantize_slider_value(lo_raw, min, max, step);
        let q_hi = quantize_slider_value(hi_raw, min, max, step);

        prop_assert!(q_lo.is_finite() && q_hi.is_finite());
        prop_assert!(q_lo >= min && q_lo <= max);
        prop_assert!(q_hi >= min && q_hi <= max);
        prop_assert!(q_lo <= q_hi + 1e-9);

        let q_again = quantize_slider_value(q_lo, min, max, step);
        prop_assert!((q_again - q_lo).abs() <= 1e-9);

        let frac = slider_fraction(q_lo, min, max);
        prop_assert!((0.0..=1.0).contains(&frac));
    }

    #[test]
    fn date_reel_gregorian_and_spin_sequences_stay_valid(
        year in 1900_i32..=2100,
        month in 1_u8..=12,
        day in 1_u8..=31,
        hour in 0_u8..=23,
        minute in 0_u8..=59,
        day_shift in -5000_i32..=5000,
        spins in prop::collection::vec((date_column_strategy(), -25_isize..=25), 0..=30),
        use_24h in any::<bool>(),
    ) {
        let hour_cycle = if use_24h {
            HourCycle::TwentyFour
        } else {
            HourCycle::Twelve
        };
        let mut current = DateReelValue {
            year,
            month,
            day,
            hour,
            minute,
        }
        .normalized();

        for (col, delta) in spins {
            current = spin_date_reel_column(current, col, delta, 1900, 2100, 5, hour_cycle);
            prop_assert!((1900..=2100).contains(&current.year));
            prop_assert!((1..=12).contains(&current.month));
            let max_d = days_in_month(current.year, current.month);
            prop_assert!((1..=max_d).contains(&current.day));
            prop_assert!(current.hour <= 23);
            prop_assert!(current.minute <= 59);
        }

        let shifted = current.add_days(day_shift).add_days(-day_shift);
        prop_assert_eq!(shifted, current);

        let iso = current.to_iso(GlassDateReelMode::Datetime);
        let parsed = DateReelValue::from_iso(&iso);
        prop_assert_eq!(parsed, Some(current));
    }

    #[test]
    fn toast_manager_command_sequences_preserve_state_invariants(
        cmds in prop::collection::vec(toast_cmd_strategy(), 1..=50),
        visible_cap in 1_usize..=6,
    ) {
        let motion = ToastMotion::sonner();
        let clock = Clock::manual(UNIX_EPOCH);
        let mut now = clock.now();
        let mut manager: ToastManager<u64, u64> = ToastManager::new(motion);
        let mut next_id = 1_u64;
        let mut paused = false;
        let mut known_ids: Vec<u64> = Vec::new();

        for cmd in cmds {
            match cmd {
                ToastCmd::Push { timeout_ms } => {
                    let id = next_id;
                    next_id = next_id.wrapping_add(1);
                    let replaced = manager.push(
                        id,
                        id,
                        ToastOptions::timeout(timeout_ms.map(Duration::from_millis)),
                        now,
                    );
                    prop_assert!(replaced.is_none());
                    known_ids.push(id);
                }
                ToastCmd::Dismiss { target_slot } => {
                    let target = known_ids
                        .get(target_slot)
                        .copied()
                        .unwrap_or(999_999);
                    let _ = manager.dismiss(&target, now);
                }
                ToastCmd::Advance { dt_ms } => {
                    let present_before: HashSet<u64> = manager
                        .iter()
                        .filter(|(_, _, st)| *st == ToastTransitionStatus::Present)
                        .map(|(id, _, _)| *id)
                        .collect();
                    now += Duration::from_millis(dt_ms);
                    drop(manager.advance(now, paused));
                    if paused {
                        for id in present_before {
                            let still_present = manager.iter().any(|(cur_id, _, st)| {
                                *cur_id == id && st == ToastTransitionStatus::Present
                            });
                            prop_assert!(still_present, "paused toast {id} expired");
                        }
                    }
                }
                ToastCmd::SetPaused(p) => {
                    paused = p;
                }
            }

            let mut seen_ids = HashSet::new();
            for (id, _, _) in manager.iter() {
                prop_assert!(seen_ids.insert(*id), "duplicate toast id {id}");
            }
            let visible_active = manager
                .visible(visible_cap)
                .filter(|(_, _, st)| *st != ToastTransitionStatus::Ending)
                .count();
            prop_assert!(visible_active <= visible_cap);
        }

        let stale_dismiss = manager.dismiss(&u64::MAX, now);
        prop_assert!(!stale_dismiss);

        let finite_only_ids: Vec<u64> = manager
            .iter()
            .map(|(id, _, _)| *id)
            .collect();
        let mut drain_mgr: ToastManager<u64, u64> = ToastManager::new(motion);
        for id in finite_only_ids {
            let _ = drain_mgr.push(
                id,
                id,
                ToastOptions::timeout(Some(Duration::from_secs(5))),
                now,
            );
        }
        now += motion.duration;
        drop(drain_mgr.advance(now, false));
        now += Duration::from_secs(6);
        drop(drain_mgr.advance(now, false));
        now += motion.exit_duration;
        drop(drain_mgr.advance(now, false));
        prop_assert!(drain_mgr.is_empty());
    }

    #[test]
    fn accordion_state_machine_preserves_single_and_multiple_invariants(
        toggles in prop::collection::vec(0_usize..5, 1..=40),
    ) {
        let keys = ["a", "b", "c", "d", "e"];

        let mut single_collapsible: Vec<SharedString> = Vec::new();
        let mut single_locked: Vec<SharedString> = Vec::new();
        let mut multi: Vec<SharedString> = Vec::new();

        for idx in toggles {
            let Some(&target) = keys.get(idx) else {
                continue;
            };
            single_collapsible = apply_accordion_toggle(&single_collapsible, target, false, true);
            prop_assert!(single_collapsible.len() <= 1);

            single_locked = apply_accordion_toggle(&single_locked, target, false, false);
            prop_assert_eq!(single_locked.len(), 1);

            multi = apply_accordion_toggle(&multi, target, true, true);
            let unique: HashSet<&str> = multi.iter().map(AsRef::as_ref).collect();
            prop_assert_eq!(unique.len(), multi.len());
            prop_assert!(multi.len() <= keys.len());
        }
    }

    #[test]
    fn email_validator_never_panics_and_accepts_well_formed_addresses(
        arbitrary in "\\PC{0,96}",
        local in "[a-zA-Z0-9._+-]{1,20}",
        host in "[a-zA-Z0-9-]{1,16}",
        tld in "[a-zA-Z]{2,8}",
    ) {
        let result = validate_email(&arbitrary);
        if arbitrary.trim().is_empty() {
            prop_assert_eq!(result, Err(EmailValidationError::Missing));
        }
        let valid_email = format!("{local}@{host}.{tld}");
        prop_assert_eq!(validate_email(&valid_email), Ok(()));
    }

    #[test]
    fn slide_to_confirm_progress_is_clamped_and_respects_threshold(
        translation_x in -500.0_f32..1000.0,
        travel in -50.0_f32..600.0,
        threshold in 0.4_f32..=1.0,
    ) {
        let p = slide_progress(translation_x, travel);
        prop_assert!(p.is_finite());
        prop_assert!((0.0..=1.0).contains(&p));

        let confirmed_no_flick = should_confirm_drag(translation_x, 0.0, travel, threshold);
        prop_assert_eq!(confirmed_no_flick, p >= threshold);

        let p_higher = slide_progress(translation_x + 25.0, travel);
        prop_assert!(p_higher + 1e-6 >= p);
    }
}

#[test]
fn gregorian_leap_year_boundaries_are_exact() {
    assert_eq!(days_in_month(2000, 2), 29);
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(1900, 2), 28);
    assert_eq!(days_in_month(2026, 2), 28);
}

#[test]
fn all_wgsl_shaders_satisfy_formal_static_contracts() {
    assert_eq!(ALL_SHADER_ASSETS.len(), 5);
    for asset in ALL_SHADER_ASSETS {
        let shader = Shader::compile(asset.source)
            .unwrap_or_else(|err| panic!("shader `{}` failed validation: {err}", asset.name));
        assert!(
            !shader.animated(),
            "shader `{}` must not read nsh.time (0% idle GPU)",
            asset.name
        );
        assert!(
            !asset.source.contains("nsh.time"),
            "shader `{}` source must not reference nsh.time",
            asset.name
        );
        assert!(
            !has_fwidth_in_conditional(asset.source),
            "shader `{}` must not call fwidth() inside conditional branches",
            asset.name
        );
        let size = shader.uniform_size();
        assert!(
            size > 0 && size <= MAX_UNIFORM_BYTES && size.is_multiple_of(16),
            "shader `{}` uniform buffer size {size} violates alignment or max limit",
            asset.name
        );
        for field in shader.uniforms() {
            assert!(
                field.offset.is_multiple_of(4),
                "shader `{}` field `{}` offset {} not 4-byte aligned",
                asset.name,
                field.name,
                field.offset
            );
            assert!(
                field.offset < size,
                "shader `{}` field `{}` offset {} exceeds uniform size {size}",
                asset.name,
                field.name,
                field.offset
            );
            assert!(
                matches!(
                    field.ty,
                    UniformType::F32
                        | UniformType::Vec2
                        | UniformType::Vec4
                        | UniformType::Vec4Array(_)
                ),
                "shader `{}` field `{}` uses unexpected uniform type {:?}",
                asset.name,
                field.name,
                field.ty
            );
        }
    }
}

#[test]
fn all_svg_icons_and_brands_have_no_mask_and_parse_cleanly() {
    for &icon_variant in IconName::ALL {
        assert!(verify_icon_variant_in_all(icon_variant));
        let markup = stroke_svg_markup(icon_variant);
        assert!(
            !markup.to_ascii_lowercase().contains("<mask"),
            "icon `{icon_variant:?}` contains forbidden <mask tag"
        );
        assert!(
            drawing(&markup).is_ok(),
            "icon `{icon_variant:?}` failed nsh_core::svg::drawing parse"
        );
    }

    for &brand_variant in BrandMark::ALL {
        assert!(verify_brand_variant_in_all(brand_variant));
        let markup = brand_markup(brand_variant);
        assert!(
            !markup.to_ascii_lowercase().contains("<mask"),
            "brand `{brand_variant:?}` contains forbidden <mask tag"
        );
        assert!(
            drawing(markup).is_ok(),
            "brand `{brand_variant:?}` failed nsh_core::svg::drawing parse"
        );
    }
}
