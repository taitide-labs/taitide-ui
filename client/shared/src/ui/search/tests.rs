use std::time::{Duration, UNIX_EPOCH};

use nsh_core::{platform::Os, time::Clock};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

use super::*;
use crate::icons::IconName;

fn demo_layers() -> Vec<GlassSearchLayer> {
    let files = [
        "Friday khutbah notes.md",
        "Hajj checklist.pdf",
        "Ramadan plan.md",
    ];
    vec![
        GlassSearchLayer::new(
            "apps",
            "Apps",
            IconName::Menu,
            vec![
                GlassSearchItem::new("calendar", "Calendar").keywords(["hijri"]),
                GlassSearchItem::new("notes", "Notes"),
                GlassSearchItem::new("prayer-times", "Prayer times").keywords(["salah"]),
            ],
        ),
        GlassSearchLayer::new("files", "Files", IconName::Folder, Vec::new()).with_async_search(
            move |query, responder| {
                let q = query.to_lowercase();
                let matched: Vec<GlassSearchItem> = files
                    .iter()
                    .filter(|name| name.to_lowercase().contains(&q))
                    .map(|name| GlassSearchItem::new(*name, *name).description("Documents"))
                    .collect();
                drop(set_timeout(Duration::from_millis(500), move || {
                    responder.resolve(matched);
                }));
            },
        ),
        GlassSearchLayer::new(
            "people",
            "People",
            IconName::Bell,
            vec![GlassSearchItem::new("bilal", "Bilal ibn Rabah").description("The first muezzin")],
        ),
        GlassSearchLayer::new(
            "actions",
            "Actions",
            IconName::Sparkles,
            vec![GlassSearchItem::new("new-note", "New note").keywords(["create"])],
        ),
    ]
}

#[component]
fn SearchHost() -> impl IntoElement {
    let opened = signal(None::<String>);
    let placeholder = computed(move || match opened.get() {
        Some(item) => SharedString::from(format!("Opened {item}. Search again")),
        None => SharedString::from("Search"),
    });

    view().w_full().p_6().gap_4().child(
        glass_search(demo_layers())
            .label("Search")
            .placeholder(placeholder)
            .layers_after_ms(200)
            .limit(3)
            .on_action(move |action| {
                opened.set(Some(action.item_label.to_string()));
            }),
    )
}

fn start_search() -> Headless {
    let mut config = EngineConfig::new(windowed_root::<SearchHost>());
    config.environment.os = Os::MacOs;
    config.clock = Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000));
    Headless::start(config).unwrap()
}

#[test]
fn search_filters_sync_and_async_layers_and_resets_on_action() {
    let mut app = start_search();
    app.wait_for("Search").unwrap();

    app.type_text("Search", "n").unwrap();
    app.wait_for("Notes").unwrap();
    app.wait_for("New note").unwrap();

    app.fast_forward(Duration::from_millis(600)).unwrap();
    app.wait_for("Friday khutbah notes.md").unwrap();

    app.press("Notes").unwrap();
    app.wait_for("Opened Notes. Search again").unwrap();
}

#[test]
fn search_layer_droplets_bud_after_delay_and_filter_single_layer() {
    let mut app = start_search();
    app.wait_for("Search").unwrap();

    app.press("Search").unwrap();
    app.fast_forward(Duration::from_millis(300)).unwrap();
    app.wait_for("label:Apps").unwrap();

    app.press("label:Apps").unwrap();
    app.wait_for("Calendar").unwrap();
    app.wait_for("Notes").unwrap();
}

#[test]
fn search_inline_completion_tab_accepts_and_escape_dismisses() {
    let mut app = start_search();
    app.wait_for("Search").unwrap();

    app.type_text("Search", "n").unwrap();
    app.wait_for("otes").unwrap();
    app.wait_for(" — Apps").unwrap();

    app.press_key("tab").unwrap();
    app.wait_for("Notes").unwrap();

    app.press_key("escape").unwrap();
    app.wait_for_gone("New note", Duration::from_secs(2))
        .unwrap();
}
