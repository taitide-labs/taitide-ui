use std::time::{Duration, SystemTime};

use nsh_engine::{Clock, EngineConfig, Environment, Idiom, Os, Points, Size};
use nsh_testing::{Headless, windowed_root};

use crate::DocsIntroductionPage;

fn desktop_page() -> Headless {
    let mut cfg = EngineConfig::new(windowed_root::<DocsIntroductionPage>());
    cfg.viewport = Size::new(Points(1440.0), Points(900.0));
    cfg.clock = Clock::manual(SystemTime::UNIX_EPOCH);
    cfg.environment = Environment {
        os: Os::MacOs,
        idiom: Idiom::Desktop,
        ..Environment::default()
    };
    Headless::start(cfg).unwrap()
}

#[test]
fn markdown_preview_dialog_renders_nonzero_body_and_full_content() {
    let mut app = desktop_page();
    app.wait_for("id:markdown-button").unwrap();
    app.press("id:markdown-button").unwrap();
    app.wait_for("introduction.md").unwrap();
    app.wait_for("id:markdown-dialog-body").unwrap();

    let body_layout = app
        .screen()
        .layout("id:markdown-dialog-body")
        .unwrap()
        .expect("markdown dialog body should be laid out");
    assert!(
        !body_layout.hidden,
        "markdown dialog body should be visible"
    );
    assert!(
        body_layout.bounds.size.height.0 > 200.0,
        "markdown dialog body height collapsed to {}",
        body_layout.bounds.size.height.0
    );
    assert!(
        app.screen()
            .texts()
            .iter()
            .any(|t| t.contains("# Introduction") && t.contains("Copy the files verbatim.")),
        "expected full INTRODUCTION_MARKDOWN text inside dialog body"
    );
}

#[test]
fn hero_lead_widens_to_680_at_1440_viewport() {
    let mut app = desktop_page();
    let lead = "Glass components for React. Copy a file, get exactly what the demo shows.";
    app.wait_for(lead).unwrap();
    let layout = app
        .screen()
        .layout(lead)
        .unwrap()
        .expect("hero lead text layout");
    assert!(
        layout.bounds.size.width.0 >= 675.0,
        "expected widened hero lead box (~680pt), got width={}",
        layout.bounds.size.width.0
    );
}

#[test]
fn search_tile_shows_all_three_results_without_clipping_in_grid() {
    let mut app = desktop_page();
    app.wait_for("Search").unwrap();
    app.type_text("Search", "n").unwrap();
    app.wait_for("Notes").unwrap();
    app.wait_for("New note").unwrap();
    app.fast_forward(Duration::from_millis(600)).unwrap();
    app.wait_for("Nawawi forty hadith.pdf").unwrap();

    let footer_layout = app
        .screen()
        .layout("label:Open: Search")
        .unwrap()
        .expect("missing layout for Search tile footer");
    let tile_top_y = footer_layout.bounds.origin.y.0 - 420.0;

    for expected in ["Notes", "Nawawi forty hadith.pdf", "New note"] {
        let layout = app
            .screen()
            .layout(expected)
            .unwrap()
            .unwrap_or_else(|| panic!("missing layout for search result `{expected}`"));
        let top = layout.bounds.origin.y.0;
        let bottom = top + layout.bounds.size.height.0;
        assert!(
            layout.bounds.size.width.0 <= 300.0,
            "search result `{expected}` exceeded 300pt container width: {:?}",
            layout.bounds
        );
        assert!(
            top >= tile_top_y && bottom <= footer_layout.bounds.origin.y.0,
            "search result `{expected}` ({top}..{bottom}) clipped outside tile stage ({tile_top_y}..{})",
            footer_layout.bounds.origin.y.0
        );
    }
}
