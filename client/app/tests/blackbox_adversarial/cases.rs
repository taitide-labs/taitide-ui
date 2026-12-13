use std::time::{Duration, UNIX_EPOCH};

use nsh_app_taitide_ui::App;
use nsh_core::platform::{Idiom, Os};
use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Environment, Points, Root, Size};
use nsh_testing::Headless;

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

fn ensure(cond: bool, msg: impl Into<String>) -> Result<(), String> {
    if cond { Ok(()) } else { Err(msg.into()) }
}

fn assert_layout_nodes_finite(app: &Headless, context: &str) -> Result<(), String> {
    let nodes = app.screen().layout_nodes();
    ensure(!nodes.is_empty(), format!("{context}: empty layout tree"))?;
    for node in &nodes {
        if node.hidden {
            continue;
        }
        let b = node.bounds;
        ensure(
            b.origin.x.0.is_finite()
                && b.origin.y.0.is_finite()
                && b.size.width.0.is_finite()
                && b.size.height.0.is_finite()
                && b.size.width.0 >= 0.0
                && b.size.height.0 >= 0.0,
            format!(
                "{context}: invalid bounds on node id={} kind={:?} w={} h={}",
                node.id, node.kind, b.size.width.0, b.size.height.0
            ),
        )?;
    }
    Ok(())
}

#[test]
fn adv_01_copy_page_rapid_double_click_partial_timer_retrigger() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:copy-page")?;
    app.pause_clock()?;

    app.press("id:copy-page")?;
    ensure(
        app.screen().shows("Copied"),
        "Copy page did not switch to `Copied` after first click",
    )?;
    app.fast_forward(Duration::from_millis(700))?;
    app.press("id:copy-page")?;
    app.fast_forward(Duration::from_millis(1000))?;

    ensure(
        app.screen().shows("Copied"),
        "Copy page prematurely reset to `Copy page` from the orphaned first timer after re-trigger",
    )?;

    app.fast_forward(Duration::from_millis(600))?;
    ensure(
        app.screen().shows("Copy page") && !app.screen().shows("Copied"),
        "Copy page failed to return to `Copy page` after full second timeout",
    )
}

#[test]
fn adv_02_theme_toggle_rapid_triple_click_mid_sweep() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:theme-toggle")?;
    app.pause_clock()?;
    ensure(
        !app.screen().selected("id:theme-toggle")?,
        "expected initial light theme",
    )?;

    app.press("id:theme-toggle")?;
    app.run_for(Duration::from_millis(300))?;
    app.press("id:theme-toggle")?;
    app.run_for(Duration::from_millis(300))?;
    app.press("id:theme-toggle")?;
    app.run_for(Duration::from_millis(4000))?;

    let final_dark = app.screen().selected("id:theme-toggle")?;
    ensure(
        final_dark,
        "Theme toggle parity broken after 3 rapid clicks spaced 300ms apart (expected Dark=true, got false)",
    )?;
    for expected in ["Introduction", "On this page", "Play"] {
        ensure(
            app.screen().shows(expected),
            format!("Core text `{expected}` missing after rapid triple theme toggle"),
        )?;
    }
    app.press("id:demo-button-play")?;
    ensure(
        app.screen().shows("Pause"),
        "App unresponsive after rapid triple theme toggle (`Play` did not toggle to `Pause`)",
    )?;
    app.press("id:theme-toggle")?;
    app.run_for(Duration::from_millis(3000))?;
    ensure(
        !app.screen().selected("id:theme-toggle")?,
        "Theme toggle stuck in Dark after subsequent 4th toggle back to Light",
    )
}

#[test]
fn adv_03_action_button_mid_flight_cancel_reset_race() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:demo-action-deploy")?;
    app.pause_clock()?;

    app.press("id:demo-action-deploy")?;
    app.run_for(Duration::from_millis(500))?;
    let mid_flight_name = app
        .screen()
        .accessibility(Some("id:demo-action-deploy"))?
        .map(|n| n.name);
    ensure(
        !app.screen().shows("Deployed"),
        format!(
            "#01 Action Button already finished (`Deployed`) at 500ms instead of mid-flight deploying (name={mid_flight_name:?})"
        ),
    )?;
    app.press("id:demo-action-reset")?;
    app.run_for(Duration::from_millis(2000))?;

    ensure(
        app.screen().shows("Deploy to production") && !app.screen().shows("Deployed"),
        format!(
            "#01 Action Button flipped to `Deployed` from orphaned first timer after mid-flight reset (mid_flight={mid_flight_name:?}, shows_deploy={}, shows_deployed={})",
            app.screen().shows("Deploy to production"),
            app.screen().shows("Deployed")
        ),
    )
}

#[test]
fn adv_04_search_async_stale_response_rapid_close() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("label:Search")?;
    app.pause_clock()?;

    app.press("label:Search")?;
    app.type_text("label:Search", "n")?;
    let immediate_file_hit = app.screen().shows("Nawawi forty hadith.pdf");
    app.fast_forward(Duration::from_millis(200))?;
    let early_file_hit = app.screen().shows("Nawawi forty hadith.pdf");
    app.clear("label:Search")?;
    let notes_right_after_clear = app.screen().shows("Notes");
    let file_right_after_clear = app.screen().shows("Nawawi forty hadith.pdf");
    app.press_key("escape")?;
    app.fast_forward(Duration::from_millis(600))?;

    let leaked_file = app.screen().shows("Nawawi forty hadith.pdf");
    let leaked_notes = app.screen().shows("Notes");
    ensure(
        !immediate_file_hit
            && !early_file_hit
            && !notes_right_after_clear
            && !file_right_after_clear
            && !leaked_file
            && !leaked_notes,
        format!(
            "#14 Search async/clear race failed (file_at_0ms={immediate_file_hit}, file_at_200ms={early_file_hit}, notes_after_clear={notes_right_after_clear}, file_after_clear={file_right_after_clear}, leaked_file_after_600ms={leaked_file}, leaked_notes_after_600ms={leaked_notes}, input_text={:?})",
            app.screen().input_text("label:Search")?
        ),
    )
}

#[test]
fn adv_05_search_async_stale_response_query_replacement() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("label:Search")?;
    app.pause_clock()?;

    app.press("label:Search")?;
    app.type_text("label:Search", "n")?;
    app.fast_forward(Duration::from_millis(200))?;
    app.clear("label:Search")?;
    app.type_text("label:Search", "xyz_no_match")?;
    app.fast_forward(Duration::from_millis(600))?;

    ensure(
        !app.screen().shows("Nawawi forty hadith.pdf"),
        "#14 Search overwrote `xyz_no_match` with stale async result `Nawawi forty hadith.pdf`",
    )?;
    ensure(
        !app.screen().shows("Notes"),
        "#14 Search still shows `Notes` for non-matching query `xyz_no_match`",
    )
}

#[test]
fn adv_06_overlays_mutual_exclusion_and_clean_reopen() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:demo-dropdown-menu")?;

    app.press("id:demo-dropdown-menu")?;
    app.wait_for("Duplicate")?;
    app.press("id:demo-popover")?;
    app.wait_for("We will send one notification, then leave you alone.")?;
    ensure(
        !app.screen().shows("Duplicate"),
        "Opening #12 Popover left #11 Dropdown Menu ghost (`Duplicate`) open simultaneously",
    )?;

    for round in 0..3 {
        app.back()?;
        app.wait_for_gone(
            "We will send one notification, then leave you alone.",
            Duration::from_secs(1),
        )?;
        app.press("id:demo-popover")?;
        app.wait_for("We will send one notification, then leave you alone.")
            .map_err(|err| format!("Popover reopen round {round} failed: {err}"))?;
    }
    app.back()?;
    app.wait_for_gone(
        "We will send one notification, then leave you alone.",
        Duration::from_secs(1),
    )?;
    Ok(())
}

#[test]
fn adv_07_menu_submenu_back_dismiss_and_reopen() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:demo-menu")?;

    app.press("id:demo-menu")?;
    app.wait_for("text:Move to")?;
    app.press("text:Move to")?;
    app.wait_for("text:Archive")?;

    app.back()?;
    app.wait_for_gone("text:Archive", Duration::from_secs(1))?;
    ensure(
        !app.screen().shows("Save to library"),
        "#13 Menu `back()` dismissed submenu `Archive` but left root menu `Save to library` open",
    )?;

    app.press("id:demo-menu")?;
    app.wait_for("text:Move to")?;
    app.press("text:Move to")?;
    app.wait_for("text:Archive")?;
    app.press("text:Archive")?;
    app.wait_for_gone("text:Save to library", Duration::from_secs(1))?;
    Ok(())
}

#[test]
fn adv_08_input_full_validation_state_machine() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:demo-input-subscribe")?;

    app.press("id:demo-input-subscribe")?;
    app.wait_for("Enter your email address.")?;

    app.type_text("label:Email", "bad")?;
    ensure(
        !app.screen().shows("Enter your email address."),
        "Typing into #15 Input did not immediately clear `Enter your email address.` error",
    )?;

    app.press("id:demo-input-subscribe")?;
    app.wait_for("Enter a valid email address.")?;

    app.clear("label:Email")?;
    app.type_text("label:Email", "user@example.com")?;
    ensure(
        !app.screen().shows("Enter a valid email address."),
        "Editing #15 Input to valid email did not clear `Enter a valid email address.` error",
    )?;

    app.press("id:demo-input-subscribe")?;
    app.wait_for("Subscribed")?;

    app.type_text("label:Email", "x")?;
    app.wait_for("Subscribe")?;
    ensure(
        !app.screen().shows("Subscribed"),
        "Editing #15 Input after subscribing did not revert button from `Subscribed` to `Subscribe`",
    )
}

#[test]
fn adv_09_input_adversarial_strings() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:demo-input-subscribe")?;

    let long_ascii = "a".repeat(300);
    let cases: [(&str, &str, bool); 5] = [
        ("300-char ASCII", long_ascii.as_str(), false),
        ("whitespace-only", "   ", true),
        ("multi-at", "a@b@c.com", false),
        ("unicode-emoji-space", "用户@测试.中国 🚀", false),
        ("control-char-tab", "a\tb@example.com", false),
    ];

    for (name, payload, allow_missing_msg) in cases {
        app.clear("label:Email")?;
        app.type_text("label:Email", payload)?;
        app.press("id:demo-input-subscribe")?;
        let shows_subscribed = app.screen().shows("Subscribed");
        let shows_invalid = app.screen().shows("Enter a valid email address.");
        let shows_missing = app.screen().shows("Enter your email address.");
        let valid_rejection =
            !shows_subscribed && (shows_invalid || (allow_missing_msg && shows_missing));
        ensure(
            valid_rejection,
            format!(
                "#15 Input adversarial case `{name}` failed validation (subscribed={shows_subscribed}, invalid_msg={shows_invalid}, missing_msg={shows_missing})"
            ),
        )?;
    }
    Ok(())
}

#[test]
fn adv_10_dialog_cancel_vs_save_isolation_and_empty_title_guard() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:demo-dialog-trigger")?;

    app.press("id:demo-dialog-trigger")?;
    app.wait_for("Rename Board")?;
    app.clear("label:Board name")?;
    app.type_text("label:Board name", "Temp Draft")?;
    app.press("Cancel")?;
    app.wait_for_gone("Rename Board", Duration::from_secs(1))?;

    ensure(
        app.screen().shows("Spring launch") && !app.screen().shows("Temp Draft"),
        "#16 Dialog Cancel leaked `Temp Draft` onto trigger label",
    )?;

    app.press("id:demo-dialog-trigger")?;
    app.wait_for("Rename Board")?;
    let reopened_input = app
        .screen()
        .input_text("label:Board name")?
        .map(str::to_owned);
    ensure(
        reopened_input.as_deref() == Some("Spring launch"),
        format!(
            "#16 Dialog reopened input retained cancelled draft instead of `Spring launch`: got {reopened_input:?}"
        ),
    )?;

    app.clear("label:Board name")?;
    app.type_text("label:Board name", "   ")?;
    app.press("Save")?;
    if !app.screen().shows("Rename Board") {
        ensure(
            app.screen().shows("Spring launch"),
            "#16 Dialog accepted whitespace-only title and wiped `Spring launch`",
        )?;
        app.press("id:demo-dialog-trigger")?;
        app.wait_for("Rename Board")?;
    }

    app.clear("label:Board name")?;
    app.type_text("label:Board name", "Q3 Launch")?;
    app.press("Save")?;
    app.wait_for_gone("Rename Board", Duration::from_secs(1))?;
    app.wait_for("Q3 Launch")?;
    Ok(())
}

#[test]
fn adv_11_accordion_rapid_multi_click_single_mode_invariant() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("label:Shahada")?;

    let pillars = [
        (
            "label:Shahada",
            "The testimony that there is no god but Allah, and that Muhammad is His messenger.",
        ),
        (
            "label:Salah",
            "Five prayers a day, at dawn, noon, afternoon, sunset and night, facing the Kaaba.",
        ),
        (
            "label:Zakat",
            "One fortieth of the savings held for a year, given to those in need.",
        ),
        (
            "label:Sawm",
            "The fast of Ramadan: no food or drink from dawn until sunset, for a month.",
        ),
        (
            "label:Hajj",
            "The pilgrimage to Mecca, once in a lifetime for those who are able to make it.",
        ),
    ];

    for (trigger, expected_body) in pillars {
        app.press(trigger)?;
        app.wait_for(expected_body)?;
        let visible_count = pillars
            .iter()
            .filter(|(_, body)| app.screen().shows(body))
            .count();
        ensure(
            visible_count == 1,
            format!(
                "#17 Accordion Single-mode invariant violated after clicking `{trigger}`: {visible_count} bodies visible simultaneously"
            ),
        )?;
    }

    if let Err(label_err) = app.press("label:Hajj") {
        let text_press = app.press("text:Hajj");
        return Err(format!(
            "#17 Accordion clicking open item `Hajj` failed (`label:Hajj` err: {label_err}; `text:Hajj` result: {text_press:?})"
        ));
    }
    let after_toggle_count = pillars
        .iter()
        .filter(|(_, body)| app.screen().shows(body))
        .count();
    ensure(
        after_toggle_count == 0,
        format!(
            "#17 Accordion clicking open item `Hajj` did not collapse to 0 bodies (still {after_toggle_count} visible)"
        ),
    )
}

#[test]
fn adv_12_toast_burst_spam_undo_and_auto_dismiss() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:demo-toast-notify")?;
    app.pause_clock()?;

    for _ in 0..6 {
        app.press("id:demo-toast-notify")?;
    }

    let titles = [
        "Event created",
        "Message sent",
        "Hollis joined the board",
        "Invoice sent",
    ];
    let mut total_visible_matches = 0usize;
    for title in titles {
        total_visible_matches += app.screen().count(title)?;
    }
    ensure(
        (1..=4).contains(&total_visible_matches),
        format!(
            "#18 Toast burst spam stack not bounded to 1..=4 visible items: got {total_visible_matches}"
        ),
    )?;

    let undo_count = app.screen().count("Undo")?;
    let shown_titles: Vec<(&str, usize)> = titles
        .into_iter()
        .map(|title| (title, app.screen().count(title).unwrap_or(0)))
        .collect();
    let open_count = app.screen().count("Open")?;
    let view_count = app.screen().count("View")?;
    ensure(
        undo_count >= 1,
        format!(
            "#18 Toast burst spam missing `Undo` action button (titles={shown_titles:?}, undo={undo_count}, open={open_count}, view={view_count})"
        ),
    )?;
    app.press("Undo >> nth=0")?;

    app.run_for(Duration::from_secs(10))?;
    let remaining: Vec<&str> = titles
        .into_iter()
        .filter(|title| app.screen().shows(title))
        .collect();
    ensure(
        remaining.is_empty(),
        format!("#18 Toast stack did not empty after 10s auto-dismiss; remaining: {remaining:?}"),
    )
}

#[test]
fn adv_13_date_reel_rapid_preset_switching() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:demo-date-reel-hour")?;

    let presets = [
        ("id:demo-date-reel-hour", "Friday, December 11, 3:00 PM"),
        (
            "id:demo-date-reel-tomorrow",
            "Saturday, December 12, 9:00 AM",
        ),
        ("id:demo-date-reel-monday", "Monday, December 14, 9:00 AM"),
    ];

    for _ in 0..3 {
        for (selector, expected_summary) in presets {
            app.press(selector)?;
            app.wait_for(expected_summary)?;
            let shown_summaries = presets
                .iter()
                .filter(|(_, summary)| app.screen().shows(summary))
                .count();
            ensure(
                shown_summaries == 1,
                format!(
                    "#19 Date Reel preset `{selector}` left {shown_summaries} summary labels visible"
                ),
            )?;
        }
    }
    app.press("id:demo-date-reel-monday")?;
    app.wait_for("Monday, December 14, 9:00 AM")?;
    Ok(())
}

#[test]
fn adv_14_sweep_repeatable_pay_reset_cycle() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:demo-sweep-pay")?;

    for cycle in 1..=3 {
        ensure(
            app.screen().shows("$48.00") && app.screen().shows("Pay now"),
            format!("#20 Sweep cycle {cycle} did not start at `$48.00` / `Pay now`"),
        )?;
        app.press("id:demo-sweep-pay")?;
        app.run_for(Duration::from_millis(800))?;
        app.wait_for("Paid")?;
        app.wait_for("Back to the order")?;
        app.press("id:demo-sweep-reset")?;
        app.wait_for("$48.00")?;
        app.wait_for("Pay now")?;
    }
    Ok(())
}

#[test]
fn adv_15_mid_open_viewport_resize_stress() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:markdown-button")?;

    app.press("id:markdown-button")?;
    app.wait_for("introduction.md")?;
    app.set_viewport(Size::new(Points(430.0), Points(932.0)))?;
    ensure(
        app.screen().shows("introduction.md"),
        "Markdown dialog disappeared during resize to 430x932",
    )?;
    assert_layout_nodes_finite(&app, "markdown-open-430x932")?;
    app.set_viewport(Size::new(Points(1440.0), Points(900.0)))?;
    assert_layout_nodes_finite(&app, "markdown-open-restored-1440x900")?;
    app.press("label:Close Markdown preview")?;
    app.wait_for_gone("introduction.md", Duration::from_secs(1))?;

    app.press("id:demo-dialog-trigger")?;
    app.wait_for("Rename Board")?;
    app.set_viewport(Size::new(Points(430.0), Points(932.0)))?;
    ensure(
        app.screen().shows("Rename Board"),
        "#16 Dialog disappeared during resize to 430x932",
    )?;
    assert_layout_nodes_finite(&app, "dialog-open-430x932")?;
    app.set_viewport(Size::new(Points(1440.0), Points(900.0)))?;
    assert_layout_nodes_finite(&app, "dialog-open-restored-1440x900")?;
    app.press("Cancel")?;
    app.wait_for_gone("Rename Board", Duration::from_secs(1))?;
    Ok(())
}

#[test]
fn adv_16_input_subscribe_button_click_validation() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:demo-input-subscribe")?;
    app.pause_clock()?;

    app.press("id:demo-input-subscribe")?;
    ensure(
        app.screen().shows("Enter your email address."),
        "#15 Input pressing `Subscribe` button directly on empty field did not show `Enter your email address.`",
    )?;

    app.type_text("label:Email", "bad")?;
    app.press("role:button[Subscribe]")?;
    ensure(
        app.screen().shows("Enter a valid email address."),
        "#15 Input pressing `role:button[Subscribe]` directly on `bad` did not show `Enter a valid email address.`",
    )
}

#[test]
fn adv_17_search_focus_droplets_and_outside_click_dismiss() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("label:Search")?;

    app.press("label:Search")?;
    app.fast_forward(Duration::from_millis(2500))?;
    let expected_layers = ["Apps", "Files", "People", "Actions"];
    let mut missing_layers = Vec::new();
    for layer in expected_layers {
        let label_sel = format!("label:{layer}");
        let visible = app.screen().shows(layer) || app.screen().matches(&label_sel)?;
        if !visible {
            missing_layers.push(layer);
        }
    }

    app.type_text("label:Search", "n")?;
    app.wait_for("Notes")?;
    app.press("id:demo-button-play")?;
    let dismissed_on_outside = !app.screen().shows("Notes") && !app.screen().shows("New note");
    ensure(
        missing_layers.is_empty() && dismissed_on_outside,
        format!(
            "#14 Search focus/dismiss defect (missing_droplets={missing_layers:?}, dismissed_on_outside_click={dismissed_on_outside})"
        ),
    )
}

#[test]
fn adv_18_accordion_escape_collapse() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("label:Salah")?;

    let body = "Five prayers a day, at dawn, noon, afternoon, sunset and night, facing the Kaaba.";
    app.press("label:Salah")?;
    app.wait_for(body)?;

    app.press_key("escape")?;
    ensure(
        !app.screen().shows(body),
        "#17 Accordion did not collapse expanded `Salah` item on Escape key",
    )
}

#[test]
fn adv_19_toast_3x_stack_and_expand() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("id:demo-toast-notify")?;
    app.pause_clock()?;

    for _ in 0..3 {
        app.press("id:demo-toast-notify")?;
    }

    let known_titles = [
        "Event created",
        "Message sent",
        "Hollis joined the board",
        "Invoice sent",
        "Backup complete",
    ];
    let present: Vec<&str> = known_titles
        .into_iter()
        .filter(|title| app.screen().shows(title))
        .collect();
    ensure(
        present.len() >= 3,
        format!(
            "#18 Toast 3x rapid Notify did not retain 3 stacked/accessible toasts; visible={present:?}"
        ),
    )?;

    let top_title = if app.screen().shows("Backup complete") {
        "Backup complete"
    } else {
        present
            .last()
            .copied()
            .ok_or_else(|| "#18 Toast missing any visible toast title".to_owned())?
    };
    app.press(top_title)?;

    let has_show_less = app.screen().shows("Show less");
    let notifications_count = app.screen().count("Notifications")?;
    ensure(
        has_show_less && notifications_count >= 2,
        format!(
            "#18 Toast clicking top stack (`{top_title}`) did not expand list with `Notifications` header and `Show less` (has_show_less={has_show_less}, notifications_count={notifications_count}, visible_titles={present:?})"
        ),
    )
}

#[test]
fn adv_20_chrome_toc_scroll_spy_at_top() -> Result<(), String> {
    let mut app = desktop_app()?;
    app.wait_for("On this page")?;

    let mut toc_selected: Vec<(String, bool)> = Vec::new();
    if let Some(root) = app.screen().accessibility(None)? {
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            if matches!(
                node.name.as_str(),
                "How it works" | "Browser support" | "The one rule"
            ) {
                toc_selected.push((node.name.clone(), node.selected));
            }
            for child in node.children {
                stack.push(child);
            }
        }
    }
    let bad_selected: Vec<&str> = toc_selected
        .iter()
        .filter(|(name, sel)| *sel && (name == "Browser support" || name == "The one rule"))
        .map(|(name, _)| name.as_str())
        .collect();
    ensure(
        bad_selected.is_empty(),
        format!(
            "Chrome TOC scroll-spy at scroll y=0 marked bottom section(s) selected: {bad_selected:?} (all={toc_selected:?})"
        ),
    )?;

    let nodes = app.screen().layout_nodes();
    let find_toc_y = |label: &str| -> Result<f32, String> {
        nodes
            .iter()
            .filter(|n| {
                !n.hidden
                    && n.bounds.left().0 >= 1000.0
                    && n.text.as_ref().is_some_and(|t| t.text.text == label)
            })
            .map(|n| (n.bounds.top().0 + n.bounds.bottom().0) * 0.5)
            .next()
            .ok_or_else(|| format!("Chrome TOC label `{label}` not found at x>=1000"))
    };
    let hy = find_toc_y("How it works")?;
    let by = find_toc_y("Browser support")?;
    let ry = find_toc_y("The one rule")?;
    let toc_min_y = hy.min(by).min(ry) - 20.0;
    let toc_max_y = hy.max(by).max(ry) + 20.0;
    let mut found_indicator = false;
    for node in &nodes {
        if node.hidden || node.bounds.left().0 < 1000.0 {
            continue;
        }
        let w = node.bounds.size.width.0;
        let h = node.bounds.size.height.0;
        let cy = (node.bounds.top().0 + node.bounds.bottom().0) * 0.5;
        if w > 0.0
            && w <= 3.0
            && (10.0..=50.0).contains(&h)
            && (toc_min_y..=toc_max_y).contains(&cy)
        {
            found_indicator = true;
            let d_how = (cy - hy).abs();
            let d_browser = (cy - by).abs();
            let d_rule = (cy - ry).abs();
            ensure(
                d_how <= d_browser && d_how <= d_rule,
                format!(
                    "Chrome TOC active indicator bar at scroll y=0 is aligned with bottom section instead of `How it works` (indicator_y={cy:.1}, how_y={hy:.1}, browser_y={by:.1}, rule_y={ry:.1})"
                ),
            )?;
        }
    }
    let how_selected = toc_selected
        .iter()
        .any(|(name, sel)| name == "How it works" && *sel);
    ensure(
        found_indicator || how_selected,
        format!(
            "Chrome TOC at scroll y=0 exposed neither an active indicator bar nor `How it works` selected state (toc_selected={toc_selected:?})"
        ),
    )
}
