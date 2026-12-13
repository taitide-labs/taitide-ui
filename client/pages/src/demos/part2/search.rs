//! Hero demo `#14` (`search`): multi-layer `GlassSearch` with budding droplets and async `Files`.

use std::time::Duration;

use nsh_core::prelude::*;
use taitide_shared::icons::IconName;
use taitide_shared::ui::search::{GlassSearchItem, GlassSearchLayer, glass_search};

use crate::demos::stage_grid::stage_grid;

const DEMO_FILES: &[&str] = &[
    "Friday khutbah notes.md",
    "Hajj checklist.pdf",
    "Nawawi forty hadith.pdf",
    "Ramadan plan.md",
    "Sirah reading list.md",
    "Zakat sheet.xlsx",
];

fn demo_layers() -> Vec<GlassSearchLayer> {
    vec![
        GlassSearchLayer::new(
            "apps",
            "Apps",
            IconName::Menu,
            vec![
                GlassSearchItem::new("calendar", "Calendar").keywords(["hijri"]),
                GlassSearchItem::new("maps", "Maps"),
                GlassSearchItem::new("notes", "Notes"),
                GlassSearchItem::new("prayer-times", "Prayer times").keywords(["salah", "adhan"]),
                GlassSearchItem::new("qibla", "Qibla").keywords(["compass", "kaaba"]),
                GlassSearchItem::new("quran", "Quran").keywords(["mushaf"]),
            ],
        ),
        GlassSearchLayer::new("files", "Files", IconName::Folder, Vec::new()).with_async_search(
            move |query, responder| {
                let typed = query.to_lowercase();
                let matched: Vec<GlassSearchItem> = DEMO_FILES
                    .iter()
                    .filter(|name| name.to_lowercase().contains(&typed))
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
            vec![
                GlassSearchItem::new("bilal", "Bilal ibn Rabah").description("The first muezzin"),
                GlassSearchItem::new("muadh", "Muadh ibn Jabal").description("Teacher of Yemen"),
                GlassSearchItem::new("musab", "Musab ibn Umayr").description("Envoy to Medina"),
                GlassSearchItem::new("umar", "Umar ibn al-Khattab").description("Al-Faruq"),
            ],
        ),
        GlassSearchLayer::new(
            "actions",
            "Actions",
            IconName::Sparkles,
            vec![
                GlassSearchItem::new("new-note", "New note").keywords(["create", "write"]),
                GlassSearchItem::new("sadaqah", "Give sadaqah").keywords(["charity", "donate"]),
                GlassSearchItem::new("mute", "Mute for prayer").keywords(["silence", "quiet"]),
                GlassSearchItem::new("night", "Night mode").keywords(["dark"]),
            ],
        ),
    ]
}

#[component]
fn SearchDemo() -> impl IntoElement {
    let opened = signal(None::<String>);
    let placeholder = computed(move || match opened.get() {
        Some(item) => SharedString::from(format!("Opened {item}. Search again")),
        None => SharedString::from("Search"),
    });

    view()
        .relative()
        .w_full()
        .min_h(px(300.0))
        .pt(px(40.0))
        .px(px(20.0))
        .items_center()
        .justify_start()
        .child(stage_grid(13, 7, 40.0, -86.0))
        .child(
            view().w_full().max_w(px(276.0)).child(
                glass_search(demo_layers())
                    .label("Search")
                    .placeholder(placeholder)
                    .limit(3)
                    .max_w(px(276.0))
                    .on_action(move |action| {
                        opened.set(Some(action.item_label.to_string()));
                    }),
            ),
        )
}

/// Renders the live `Search` hero stage.
pub fn render() -> AnyElement {
    search_demo().into_element()
}
