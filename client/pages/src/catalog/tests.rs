use std::time::{Duration, UNIX_EPOCH};

use nsh_core::prelude::*;
use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Points, Size};
use nsh_testing::{Headless, windowed_root};

use crate::catalog::{CATALOG, CatalogBadge, FRAMEWORKS, GET_STARTED_PAGES, TOC_ITEMS, mono_font};
use crate::demos::render_tile_demo;

#[component]
fn MonoFontProbe() -> impl IntoElement {
    text(mono_font).test_id("mono-font-probe")
}

#[test]
fn catalog_has_exact_21_live_components_and_badges() {
    assert_eq!(CATALOG.len(), 21);
    assert_eq!(CATALOG.first().map(|c| c.slug), Some("button"));
    assert_eq!(CATALOG.last().map(|c| c.slug), Some("sweep"));
    assert_eq!(FRAMEWORKS.len(), 5);
    assert_eq!(GET_STARTED_PAGES.len(), 4);
    assert_eq!(TOC_ITEMS.len(), 3);

    let new_slugs: Vec<&str> = CATALOG
        .iter()
        .filter(|c| c.badge == Some(CatalogBadge::New))
        .map(|c| c.slug)
        .collect();
    assert_eq!(new_slugs, vec!["date-reel"]);

    let updated_count = CATALOG
        .iter()
        .filter(|c| c.badge == Some(CatalogBadge::Updated))
        .count();
    assert_eq!(updated_count, 9);
}

#[test]
fn render_tile_demo_hook_covers_all_21_slugs() {
    for entry in CATALOG {
        let _el = render_tile_demo(entry.slug);
    }
}

#[test]
fn mono_font_uses_available_system_fallback() {
    let mut cfg = EngineConfig::new(windowed_root::<MonoFontProbe>());
    cfg.viewport = Size::new(Points(400.0), Points(200.0));
    cfg.clock = Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000));
    let mut app = Headless::start(cfg).unwrap();
    app.wait_for("monospace").unwrap();
    assert!(!app.screen().shows("Geist Mono"));
}
