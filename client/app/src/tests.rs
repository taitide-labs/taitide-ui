use nsh_engine::{EngineConfig, Points, Root, Size};
use nsh_testing::Headless;

fn desktop_app() -> Result<Headless, String> {
    let mut cfg = EngineConfig::new(Root::of::<crate::App>());
    cfg.viewport = Size::new(Points(1440.0), Points(900.0));
    Headless::start(cfg).map_err(|err| err.to_string())
}

fn ensure(cond: bool, msg: impl Into<String>) -> Result<(), String> {
    if cond { Ok(()) } else { Err(msg.into()) }
}

#[test]
fn app_mounts_docs_introduction() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("Introduction")?;
    for expected in [
        "Glass components for React. Copy a file, get exactly what the demo shows.",
        "How it works",
        "Browser support",
        "The one rule",
        "On this page",
        "What's new",
        "Date Reel",
        "Sweep",
        "Individual sponsors",
        "Sponsors",
        "@f",
    ] {
        ensure(
            app.screen().shows(expected),
            format!("expected screen to show `{expected}`"),
        )?;
    }
    ensure(
        app.screen().matches("label:ThriveOnDev")?,
        "expected ThriveOnDev sponsor link",
    )?;
    Ok(())
}

#[test]
fn copy_page_swaps_state_and_writes_clipboard() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:copy-page")?;
    app.press("id:copy-page")?;
    app.wait_for("Copied")?;
    let clip = app.screen().clipboard().unwrap_or_default();
    ensure(
        clip.contains("# Introduction"),
        "clipboard missing # Introduction",
    )?;
    ensure(
        clip.contains("## How it works"),
        "clipboard missing ## How it works",
    )?;
    Ok(())
}

#[test]
fn markdown_preview_opens_and_closes() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:markdown-button")?;
    app.press("id:markdown-button")?;
    app.wait_for("introduction.md")?;
    app.press("label:Close Markdown preview")?;
    app.wait_for_gone("introduction.md", std::time::Duration::from_secs(1))?;
    Ok(())
}

#[test]
fn docs_dropdown_opens_and_closes() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:dock-docs-trigger")?;
    app.press("id:dock-docs-trigger")?;
    app.wait_for("Plain text for language models")?;
    app.back()?;
    app.wait_for_gone(
        "Plain text for language models",
        std::time::Duration::from_secs(1),
    )?;
    app.press("id:dock-docs-trigger")?;
    app.wait_for("Plain text for language models")?;
    app.press("Plain text for language models")?;
    app.wait_for_gone(
        "Plain text for language models",
        std::time::Duration::from_secs(1),
    )?;
    Ok(())
}

#[test]
fn theme_toggle_switches_appearance() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:theme-toggle")?;
    ensure(
        !app.screen().selected("id:theme-toggle")?,
        "theme-toggle should start light (unselected)",
    )?;
    app.press("id:theme-toggle")?;
    app.wait_until(
        "theme-toggle becomes selected",
        std::time::Duration::from_secs(1),
        |screen| screen.selected("id:theme-toggle").unwrap_or(false),
    )?;
    app.press("id:theme-toggle")?;
    app.wait_until(
        "theme-toggle returns to light",
        std::time::Duration::from_secs(1),
        |screen| !screen.selected("id:theme-toggle").unwrap_or(true),
    )?;
    Ok(())
}

#[test]
fn narrow_viewport_shows_mobile_menu_and_hides_desktop_rails() -> Result<(), String> {
    let mut app = Headless::start(EngineConfig::new(Root::of::<crate::App>()))
        .map_err(|err| err.to_string())?;
    app.wait_for("Introduction")?;
    ensure(
        !app.screen().shows("On this page"),
        "right TOC rail should hide below 1280px",
    )?;
    app.press("label:Menu")?;
    app.wait_for("Framework")?;
    app.press("label:Close")?;
    app.wait_for_gone("Framework", std::time::Duration::from_secs(1))?;
    Ok(())
}
