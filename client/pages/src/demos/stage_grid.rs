//! Radial-faded hairline grid backdrop shared by Liquid Glass showcase demos.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;
use taitide_shared::icons::svg_data_uri;

fn grid_svg(cols: usize, rows: usize, cell: f32, stroke: &str) -> ImageSrc {
    let w = cols as f32 * cell;
    let h = rows as f32 * cell;
    let mut markup = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\">\
         <defs>\
           <radialGradient id=\"fade\" cx=\"50%\" cy=\"50%\" r=\"50%\">\
             <stop offset=\"0%\" stop-color=\"white\" stop-opacity=\"1\"/>\
             <stop offset=\"45%\" stop-color=\"white\" stop-opacity=\"0.85\"/>\
             <stop offset=\"100%\" stop-color=\"white\" stop-opacity=\"0\"/>\
           </radialGradient>\
           <mask id=\"m\"><rect width=\"{w}\" height=\"{h}\" fill=\"url(#fade)\"/></mask>\
         </defs>\
         <g mask=\"url(#m)\" stroke=\"{stroke}\" stroke-width=\"1\">"
    );
    for col in 0..=cols {
        let x = col as f32 * cell + 0.5;
        markup.push_str(&format!(
            "<line x1=\"{x}\" y1=\"0\" x2=\"{x}\" y2=\"{h}\"/>"
        ));
    }
    for row in 0..=rows {
        let y = row as f32 * cell + 0.5;
        markup.push_str(&format!(
            "<line x1=\"0\" y1=\"{y}\" x2=\"{w}\" y2=\"{y}\"/>"
        ));
    }
    markup.push_str("</g></svg>");
    svg_data_uri(&markup)
}

/// Renders a radial-faded hairline grid behind a centered demo stage.
pub fn stage_grid(cols: usize, rows: usize, cell: f32, y_offset: f32) -> impl IntoElement {
    let w = cols as f32 * cell;
    let h = rows as f32 * cell;
    let light_uri = grid_svg(cols, rows, cell, "rgba(0,0,0,0.10)");
    let dark_uri = grid_svg(cols, rows, cell, "rgba(255,255,255,0.10)");

    view()
        .absolute()
        .inset_0()
        .items_center()
        .justify_center()
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .child(
            view()
                .w(px(w))
                .h(px(h))
                .when(y_offset.abs() > 0.1, |v| v.mt(px(y_offset)))
                .child(
                    svg(move || {
                        if dark() {
                            dark_uri.clone()
                        } else {
                            light_uri.clone()
                        }
                    })
                    .w(px(w))
                    .h(px(h)),
                ),
        )
}
