//! Hero demo `#17` (`accordion`): five-pillar pill-to-card `GlassAccordion` with steppers.

use nsh_core::prelude::*;
use taitide_shared::ui::accordion::{GlassAccordionEntry, GlassAccordionVariant, glass_accordion};

use crate::demos::stage_grid::stage_grid;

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
fn AccordionDemo() -> impl IntoElement {
    view()
        .relative()
        .w_full()
        .min_h(px(520.0))
        .items_center()
        .justify_center()
        .child(stage_grid(15, 13, 40.0, 0.0))
        .child(
            glass_accordion(five_pillars())
                .variant(GlassAccordionVariant::Pills)
                .show_controls(true),
        )
}

/// Renders the live `Accordion` hero stage.
pub fn render() -> AnyElement {
    accordion_demo().into_element()
}
