use std::time::{Duration, UNIX_EPOCH};

use nsh_app_taitide_ui::App;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::{point, px};
use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Environment, Points, Root, Size};
use nsh_testing::{DragOptions, Headless};

const FIXED_EPOCH_SECS: u64 = 1_797_000_000;

fn desktop_app() -> Result<Headless, String> {
    let cfg = EngineConfig {
        viewport: Size::new(Points(1440.0), Points(900.0)),
        environment: Environment {
            os: Os::MacOs,
            idiom: Idiom::Desktop,
            ..Environment::default()
        },
        clock: Clock::manual(UNIX_EPOCH + Duration::from_secs(FIXED_EPOCH_SECS)),
        ..EngineConfig::new(Root::of::<App>())
    };
    Headless::start(cfg).map_err(|err| err.to_string())
}

fn compact_app() -> Result<Headless, String> {
    let cfg = EngineConfig {
        viewport: Size::new(Points(430.0), Points(932.0)),
        environment: Environment {
            os: Os::MacOs,
            idiom: Idiom::Phone,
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

#[test]
fn journey_chrome_copy_markdown_docs_theme_and_mobile_drawer() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("Introduction")?;

    app.press("id:copy-page")?;
    app.wait_for("Copied")?;
    let clip = app.screen().clipboard().unwrap_or_default().to_owned();
    ensure(
        clip.contains("# Introduction") && clip.contains("## The one rule"),
        "clipboard did not contain expected markdown sections",
    )?;
    app.fast_forward(Duration::from_millis(1600))?;
    app.wait_for("Copy page")?;

    app.press("id:markdown-button")?;
    app.wait_for("introduction.md")?;
    app.press("label:Close Markdown preview")?;
    app.wait_for_gone("introduction.md", Duration::from_secs(1))?;

    app.press("id:dock-docs-trigger")?;
    app.wait_for("Plain text for language models")?;
    app.back()?;
    app.wait_for_gone("Plain text for language models", Duration::from_secs(1))?;

    ensure(!app.screen().selected("id:theme-toggle")?, "expected light")?;
    app.press("id:theme-toggle")?;
    app.wait_until("theme switches to dark", Duration::from_secs(1), |screen| {
        screen.selected("id:theme-toggle").unwrap_or(false)
    })?;
    app.fast_forward(Duration::from_millis(2400))?;
    app.press("id:theme-toggle")?;
    app.wait_until(
        "theme switches back to light",
        Duration::from_secs(1),
        |screen| !screen.selected("id:theme-toggle").unwrap_or(true),
    )?;

    let mut mobile = compact_app()?;
    mobile.wait_for("Introduction")?;
    ensure(
        !mobile.screen().shows("On this page"),
        "TOC should hide on compact viewport",
    )?;
    mobile.press("label:Menu")?;
    mobile.wait_for("Framework")?;
    mobile.press("label:Close")?;
    mobile.wait_for_gone("Framework", Duration::from_secs(1))?;
    Ok(())
}

#[test]
fn journey_tiles_00_to_05_buttons_tabs_badge_slide_and_card() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:demo-button-play")?;

    app.press("id:demo-button-play")?;
    app.wait_for("Pause")?;
    app.press("id:demo-button-play")?;
    app.wait_for("Play")?;

    app.press("id:demo-action-deploy")?;
    app.run_for(Duration::from_millis(1600))?;
    app.wait_for("Deployed")?;
    app.press("id:demo-action-reset")?;
    app.wait_for("Deploy to production")?;

    app.wait_for("Distance this week")?;
    app.press("role:tab[Year]")?;
    app.wait_for("Distance this year")?;
    app.wait_for("label:2,480 km")?;
    app.press("role:tab[Day]")?;
    app.wait_for("Distance this day")?;
    app.wait_for("label:8.4 km")?;
    app.press("role:tab[Month]")?;
    app.wait_for("Distance this month")?;
    app.wait_for("label:214 km")?;

    ensure(
        app.screen().shows("Aralık") && app.screen().matches("id:demo-badge-pill")?,
        "tile #03 Badge missing expected nodes",
    )?;
    app.hover("id:demo-badge-card")?;

    app.press("id:demo-slide-snooze")?;
    app.wait_for("Snoozed")?;
    app.run_for(Duration::from_millis(1700))?;
    app.wait_for("Snooze")?;
    app.drag(
        "id:demo-slide-confirm",
        point(px(240.0), px(0.0)),
        DragOptions::default(),
    )?;
    app.wait_for("Stopped")?;
    app.run_for(Duration::from_millis(2700))?;
    app.wait_for("Slide to stop")?;

    ensure(
        app.screen().shows("Istanbul")
            && app.screen().shows("16°")
            && app.screen().shows("Cloudy")
            && app.screen().matches("id:demo-card-weather")?,
        "tile #05 Card missing expected weather content",
    )?;
    Ok(())
}

#[test]
fn journey_tiles_06_to_10_controls_select_and_button_group() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("Brightness")?;
    app.wait_for("40")?;

    let before_brightness = app
        .screen()
        .accessibility(Some("role:adjustable[Brightness]"))?
        .and_then(|node| node.value);
    app.drag(
        "role:adjustable[Brightness]",
        point(px(60.0), px(0.0)),
        DragOptions::default(),
    )?;
    let after_brightness = app
        .screen()
        .accessibility(Some("role:adjustable[Brightness]"))?
        .and_then(|node| node.value);
    ensure(
        before_brightness != after_brightness,
        format!(
            "tile #06 Slider drag should change Brightness value (before={before_brightness:?}, after={after_brightness:?})"
        ),
    )?;

    ensure(
        app.screen().shows("Notifications") && app.screen().matches("role:switch")?,
        "tile #07 Switch missing",
    )?;
    app.press("role:switch")?;
    app.press("role:switch")?;

    app.press("Remember this device")?;
    app.press("Circle")?;
    ensure(
        app.screen().shows("Remember this device") && app.screen().shows("Circle"),
        "tile #08 Checkbox labels missing",
    )?;

    app.press("id:demo-select-delivery")?;
    app.wait_for("Express")?;
    ensure(
        !app.screen().enabled("role:option[Pickup (closed today)]")?,
        "tile #09 Select disabled option should stay disabled",
    )?;
    app.press("Express")?;
    app.wait_for_gone("Same day", Duration::from_secs(1))?;
    ensure(
        app.screen().shows("Express"),
        "tile #09 Select did not commit Express",
    )?;

    app.hover("id:demo-bg-back")?;
    app.wait_for("Back")?;
    app.hover("id:demo-bg-snooze")?;
    app.wait_for("Snooze")?;
    app.press("id:demo-bg-more")?;
    app.wait_for("Mark as read")?;
    app.press("Mark as read")?;
    app.wait_for_gone("Mute thread", Duration::from_secs(1))?;
    Ok(())
}

#[test]
fn journey_tiles_11_to_15_overlays_search_and_input_validation() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:demo-dropdown-menu")?;

    app.press("id:demo-dropdown-menu")?;
    app.wait_for("Duplicate")?;
    app.press("Duplicate")?;
    app.wait_for_gone("Rename", Duration::from_secs(1))?;

    app.press("id:demo-popover")?;
    app.wait_for("We will send one notification, then leave you alone.")?;
    app.press("Tonight at 8")?;
    app.wait_for_gone(
        "We will send one notification, then leave you alone.",
        Duration::from_secs(1),
    )?;
    ensure(
        app.screen().shows("Tonight at 8"),
        "tile #12 Popover label did not update",
    )?;

    app.press("id:demo-menu")?;
    app.wait_for("Move to")?;
    app.press("Move to")?;
    app.wait_for("Archive")?;
    app.press("Archive")?;
    app.wait_for_gone("Save to library", Duration::from_secs(1))?;

    app.press("label:Search")?;
    app.fast_forward(Duration::from_millis(2100))?;
    app.wait_for("label:Apps")?;
    app.type_text("label:Search", "n")?;
    app.wait_for("Notes")?;
    app.fast_forward(Duration::from_millis(600))?;
    app.wait_for("Nawawi forty hadith.pdf")?;
    app.press("Notes")?;
    app.wait_for("Opened Notes. Search again")?;

    app.press("id:demo-input-subscribe")?;
    app.wait_for("Enter your email address.")?;
    app.fast_forward(Duration::from_millis(2400))?;
    app.wait_for_gone("Enter your email address.", Duration::from_secs(1))?;

    app.type_text("label:Email", "hollis")?;
    app.press("id:demo-input-subscribe")?;
    app.wait_for("Enter a valid email address.")?;

    app.clear("label:Email")?;
    app.type_text("label:Email", "alice@example.com")?;
    app.press("id:demo-input-subscribe")?;
    app.wait_for("Subscribed")?;
    app.type_text("label:Email", "x")?;
    app.wait_for("Subscribe")?;
    Ok(())
}

#[test]
fn journey_tiles_16_to_20_dialog_accordion_toast_date_reel_and_sweep() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:demo-dialog-trigger")?;

    app.press("id:demo-dialog-trigger")?;
    app.wait_for("Rename Board")?;
    app.clear("label:Board name")?;
    app.type_text("label:Board name", "Autumn release")?;
    app.press("Cancel")?;
    app.wait_for_gone("Rename Board", Duration::from_secs(1))?;
    ensure(
        app.screen().shows("Spring launch"),
        "tile #16 Dialog cancel should preserve name",
    )?;

    app.press("id:demo-dialog-trigger")?;
    app.wait_for("Rename Board")?;
    app.clear("label:Board name")?;
    app.type_text("label:Board name", "Winter sprint")?;
    app.press("Save")?;
    app.wait_for_gone("Rename Board", Duration::from_secs(1))?;
    app.wait_for("Winter sprint")?;

    app.press("label:Salah")?;
    app.wait_for(
        "Five prayers a day, at dawn, noon, afternoon, sunset and night, facing the Kaaba.",
    )?;
    app.press("label:Next")?;
    app.wait_for("One fortieth of the savings held for a year, given to those in need.")?;
    app.press("label:Previous")?;
    app.wait_for(
        "Five prayers a day, at dawn, noon, afternoon, sunset and night, facing the Kaaba.",
    )?;
    app.press("label:Close")?;

    app.press("id:demo-toast-notify")?;
    app.wait_for("Message sent")?;
    app.press("Undo")?;
    app.wait_for_gone("Message sent", Duration::from_secs(1))?;

    app.press("id:demo-toast-notify")?;
    app.wait_for("Event created")?;
    app.run_for(Duration::from_secs(6))?;
    app.wait_for_gone("Event created", Duration::from_secs(1))?;

    app.press("id:demo-date-reel-hour")?;
    app.wait_for("Friday, December 11, 3:00 PM")?;
    app.press("id:demo-date-reel-monday")?;
    app.wait_for("Monday, December 14, 9:00 AM")?;
    app.press("id:demo-date-reel-tomorrow")?;
    app.wait_for("Saturday, December 12, 9:00 AM")?;

    app.press("id:demo-sweep-pay")?;
    app.run_for(Duration::from_millis(800))?;
    app.wait_for("Paid")?;
    app.press("id:demo-sweep-reset")?;
    app.wait_for("$48.00")?;
    Ok(())
}
