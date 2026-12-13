use crate::catalog::{CATALOG, CatalogBadge, FRAMEWORKS, GET_STARTED_PAGES, TOC_ITEMS};
use crate::demos::render_tile_demo;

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
