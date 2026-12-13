use std::time::{Duration, UNIX_EPOCH};

use nsh_core::platform::Os;
use nsh_core::time::Clock;
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

use super::*;

fn five_pillars() -> Vec<GlassAccordionEntry> {
    vec![
        GlassAccordionEntry::new(
            "shahada",
            "Shahada",
            "The testimony that there is no god but Allah, and that Muhammad is His messenger.",
        ),
        GlassAccordionEntry::new(
            "salah",
            "Salah",
            "Five prayers a day, at dawn, noon, afternoon, sunset and night, facing the Kaaba.",
        ),
        GlassAccordionEntry::new(
            "zakat",
            "Zakat",
            "One fortieth of the savings held for a year, given to those in need.",
        ),
        GlassAccordionEntry::new(
            "sawm",
            "Sawm",
            "The fast of Ramadan: no food or drink from dawn until sunset, for a month.",
        ),
        GlassAccordionEntry::new(
            "hajj",
            "Hajj",
            "The pilgrimage to Mecca, once in a lifetime for those who are able to make it.",
        ),
    ]
}

#[component]
fn AccordionHost() -> impl IntoElement {
    view().w_full().p_4().child(glass_accordion(five_pillars()))
}

#[test]
fn accordion_expands_pill_steps_prev_next_and_closes() {
    let mut config = EngineConfig::new(windowed_root::<AccordionHost>());
    config.environment.os = Os::MacOs;
    config.clock = Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000));
    let mut app = Headless::start(config).unwrap();
    app.wait_for("Shahada").unwrap();
    app.wait_for("Salah").unwrap();

    app.press("label:Salah").unwrap();
    app.wait_for(
        "Five prayers a day, at dawn, noon, afternoon, sunset and night, facing the Kaaba.",
    )
    .unwrap();

    app.press("label:Next").unwrap();
    app.wait_for("One fortieth of the savings held for a year, given to those in need.")
        .unwrap();

    app.press("label:Previous").unwrap();
    app.wait_for(
        "Five prayers a day, at dawn, noon, afternoon, sunset and night, facing the Kaaba.",
    )
    .unwrap();

    app.press("label:Close").unwrap();
    app.wait_for("label:Salah").unwrap();
}

#[test]
fn accordion_escape_dismisses_open_card() {
    let mut config = EngineConfig::new(windowed_root::<AccordionHost>());
    config.environment.os = Os::MacOs;
    config.clock = Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000));
    let mut app = Headless::start(config).unwrap();
    app.wait_for("Shahada").unwrap();

    app.press("label:Shahada").unwrap();
    app.wait_for(
        "The testimony that there is no god but Allah, and that Muhammad is His messenger.",
    )
    .unwrap();

    app.press_key("escape").unwrap();
    app.wait_for("label:Shahada").unwrap();
}
