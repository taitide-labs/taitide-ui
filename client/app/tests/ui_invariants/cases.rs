use std::fmt::Write as _;
use std::time::{Duration, UNIX_EPOCH};

use nsh_app_taitide_ui::App;
use nsh_core::WorkCounts;
use nsh_core::platform::{ColorScheme, Idiom, Os};
use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Environment, Points, Root, Size};
use nsh_testing::Headless;
use taitide_pages::catalog::{CATALOG, FRAMEWORKS, GET_STARTED_PAGES, TOC_ITEMS};

const FIXED_EPOCH_SECS: u64 = 1_797_000_000;

fn manual_app(
    width: f32,
    height: f32,
    color_scheme: ColorScheme,
    reduce_motion: bool,
    font_scale: f32,
) -> Result<Headless, String> {
    let idiom = if width < 600.0 {
        Idiom::Phone
    } else if width < 1100.0 {
        Idiom::Pad
    } else {
        Idiom::Desktop
    };
    let cfg = EngineConfig {
        viewport: Size::new(Points(width), Points(height)),
        environment: Environment {
            os: Os::MacOs,
            idiom,
            color_scheme,
            reduce_motion,
            font_scale,
            ..Environment::default()
        },
        clock: Clock::manual(UNIX_EPOCH + Duration::from_secs(FIXED_EPOCH_SECS)),
        ..EngineConfig::new(Root::of::<App>())
    };
    Headless::start(cfg).map_err(|err| err.to_string())
}

fn ensure(cond: bool, msg: impl Into<String>) -> Result<(), String> {
    if cond { Ok(()) } else { Err(msg.into()) }
}

fn counts_delta(before: WorkCounts, after: WorkCounts) -> WorkCounts {
    let mut delta = WorkCounts::default();
    delta.ops = after.ops.saturating_sub(before.ops);
    delta.commits = after.commits.saturating_sub(before.commits);
    delta.mount_items = after.mount_items.saturating_sub(before.mount_items);
    delta.layouts = after.layouts.saturating_sub(before.layouts);
    delta.text_measures = after.text_measures.saturating_sub(before.text_measures);
    delta
}

fn verify_matrix_cell(
    vp_name: &str,
    width: f32,
    height: f32,
    scheme: ColorScheme,
    reduce_motion: bool,
    font_scale: f32,
) -> Result<(), String> {
    let mut app = manual_app(width, height, scheme, reduce_motion, font_scale)?;
    app.wait_for("Introduction")?;

    for expected in [
        "Glass components for React. Copy a file, get exactly what the demo shows.",
        "How it works",
        "Browser support",
        "The one rule",
    ] {
        ensure(
            app.screen().shows(expected),
            format!(
                "{vp_name}/{scheme:?}/rm={reduce_motion}/fs={font_scale}: missing `{expected}`"
            ),
        )?;
    }

    if width >= 1280.0 {
        ensure(
            app.screen().shows("On this page") && app.screen().shows("What's new"),
            format!("{vp_name}: desktop rails missing"),
        )?;
    } else if width < 600.0 {
        ensure(
            !app.screen().shows("On this page") && app.screen().matches("label:Menu")?,
            format!("{vp_name}: compact responsive layout mismatch"),
        )?;
    }

    let initial_dark = scheme == ColorScheme::Dark;
    ensure(
        app.screen().selected("id:theme-toggle")? == initial_dark,
        format!("{vp_name}: initial theme-toggle selected mismatch for {scheme:?}"),
    )?;

    app.press("id:theme-toggle")?;
    let expected_after = !initial_dark;
    if reduce_motion {
        let _settled = app.settle();
        ensure(
            app.screen().selected("id:theme-toggle")? == expected_after,
            format!("{vp_name}: reduce_motion theme toggle did not settle immediately"),
        )?;
    } else {
        app.wait_until(
            "theme-toggle flips under manual clock",
            Duration::from_secs(1),
            |screen| {
                screen
                    .selected("id:theme-toggle")
                    .unwrap_or(!expected_after)
                    == expected_after
            },
        )?;
    }
    Ok(())
}

#[test]
fn viewport_theme_accessibility_matrix_invariants() -> Result<(), String> {
    let viewports = [
        ("desktop", 1440.0_f32, 900.0_f32),
        ("tablet", 1024.0_f32, 768.0_f32),
        ("compact", 430.0_f32, 932.0_f32),
    ];
    let schemes = [ColorScheme::Light, ColorScheme::Dark];
    let motions = [false, true];
    let scales = [1.0_f32, 1.25_f32];

    for (vp_name, w, h) in viewports {
        for scheme in schemes {
            for reduce_motion in motions {
                for font_scale in scales {
                    verify_matrix_cell(vp_name, w, h, scheme, reduce_motion, font_scale)?;
                }
            }
        }
    }
    Ok(())
}

#[test]
fn work_counts_steady_state_idle_is_bounded() -> Result<(), String> {
    let mut app = manual_app(1440.0, 900.0, ColorScheme::Light, true, 1.0)?;
    app.wait_for("Introduction")?;
    let _settled = app.settle();

    let before = app.work_counts()?;
    app.run_for(Duration::from_secs(2))?;
    app.fast_forward(Duration::from_secs(3))?;
    let after = app.work_counts()?;
    let delta = counts_delta(before, after);

    ensure(
        delta.commits == 0 && delta.mount_items == 0 && delta.layouts == 0,
        format!("idle churn exceeded zero budget: {delta:?}"),
    )?;
    Ok(())
}

#[test]
fn work_counts_button_press_does_not_remount_page() -> Result<(), String> {
    let mut app = manual_app(1440.0, 900.0, ColorScheme::Light, true, 1.0)?;
    app.wait_for("id:demo-button-play")?;
    let _settled = app.settle();

    let before = app.work_counts()?;
    app.press("id:demo-button-play")?;
    app.wait_for("Pause")?;
    let _settled = app.settle();
    let after = app.work_counts()?;
    let delta = counts_delta(before, after);

    ensure(
        delta.commits <= 4
            && delta.mount_items <= 220
            && delta.layouts <= 80
            && delta.text_measures <= 6
            && delta.mount_items.saturating_mul(10) < before.mount_items,
        format!(
            "button press work_counts exceeded budget: delta={delta:?}, initial_mount_items={}",
            before.mount_items
        ),
    )?;
    Ok(())
}

#[test]
fn work_counts_theme_toggle_under_reduce_motion_is_bounded() -> Result<(), String> {
    let mut app = manual_app(1440.0, 900.0, ColorScheme::Light, true, 1.0)?;
    app.wait_for("id:theme-toggle")?;
    let _settled = app.settle();

    let before = app.work_counts()?;
    app.press("id:theme-toggle")?;
    let _settled = app.settle();
    ensure(
        app.screen().selected("id:theme-toggle")?,
        "theme-toggle should become dark",
    )?;
    let after = app.work_counts()?;
    let delta = counts_delta(before, after);

    ensure(
        delta.commits <= 4
            && delta.mount_items <= 1024
            && delta.layouts <= 120
            && delta.text_measures <= 4,
        format!("theme toggle work_counts exceeded budget: {delta:?}"),
    )?;
    Ok(())
}

#[test]
fn catalog_21_tiles_are_complete_and_reachable() -> Result<(), String> {
    ensure(
        CATALOG.len() == 21,
        format!("expected 21 catalog tiles, found {}", CATALOG.len()),
    )?;
    let mut app = manual_app(1440.0, 900.0, ColorScheme::Light, true, 1.0)?;
    app.wait_for("Introduction")?;

    for (idx, entry) in CATALOG.iter().enumerate() {
        ensure(
            app.screen().shows(entry.title),
            format!("tile #{idx:02} missing title `{}`", entry.title),
        )?;
        ensure(
            app.screen().shows(entry.signature),
            format!("tile #{idx:02} missing signature `{}`", entry.signature),
        )?;
        let footer_selector = format!("label:Open: {}", entry.title);
        ensure(
            app.screen().matches(&footer_selector)?,
            format!("tile #{idx:02} missing reachable footer `{footer_selector}`"),
        )?;
    }
    Ok(())
}

#[test]
fn snapshot_app_initial_document_outline_and_catalog() -> Result<(), String> {
    let mut app = manual_app(1440.0, 900.0, ColorScheme::Light, true, 1.0)?;
    app.wait_for("Introduction")?;
    let _settled = app.settle();

    let mut report = String::new();
    writeln!(report, "=== document_outline ===").map_err(|err| err.to_string())?;
    for heading in [
        "Introduction",
        "Glass components for React. Copy a file, get exactly what the demo shows.",
        "How it works",
        "Browser support",
        "The one rule",
        "On this page",
        "What's new",
        "Sponsors",
        "Individual sponsors",
    ] {
        writeln!(report, "  [{}] {heading}", app.screen().shows(heading))
            .map_err(|err| err.to_string())?;
    }

    writeln!(report, "=== frameworks ({}) ===", FRAMEWORKS.len()).map_err(|err| err.to_string())?;
    for fw in FRAMEWORKS {
        writeln!(
            report,
            "  - {} (ready={}, shown={})",
            fw.name,
            fw.ready,
            app.screen().shows(fw.name)
        )
        .map_err(|err| err.to_string())?;
    }

    writeln!(report, "=== get_started ({}) ===", GET_STARTED_PAGES.len())
        .map_err(|err| err.to_string())?;
    for page in GET_STARTED_PAGES {
        writeln!(
            report,
            "  - {} [{}] (shown={})",
            page.slug,
            page.title,
            app.screen().shows(page.title)
        )
        .map_err(|err| err.to_string())?;
    }

    writeln!(report, "=== toc ({}) ===", TOC_ITEMS.len()).map_err(|err| err.to_string())?;
    for item in TOC_ITEMS {
        writeln!(
            report,
            "  - #{} ({}, shown={})",
            item.id,
            item.label,
            app.screen().shows(item.label)
        )
        .map_err(|err| err.to_string())?;
    }

    writeln!(report, "=== catalog_21_tiles ({}) ===", CATALOG.len())
        .map_err(|err| err.to_string())?;
    for (idx, entry) in CATALOG.iter().enumerate() {
        let footer = format!("label:Open: {}", entry.title);
        let badge = match entry.badge {
            Some(b) => format!("{b:?}"),
            None => "None".to_owned(),
        };
        writeln!(
            report,
            "  #{idx:02} {:<17} | {:<16} | badge={:<7} | title={} | sig={} | footer={}",
            entry.slug,
            entry.title,
            badge,
            app.screen().shows(entry.title),
            app.screen().shows(entry.signature),
            app.screen().matches(&footer)?
        )
        .map_err(|err| err.to_string())?;
    }

    insta::assert_snapshot!("app_initial_document_outline_and_catalog", report);
    Ok(())
}
