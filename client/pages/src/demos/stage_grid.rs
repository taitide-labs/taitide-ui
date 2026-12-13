//! Radial-faded hairline grid backdrop shared by Liquid Glass showcase demos.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;
use taitide_shared::icons::svg_data_uri;

#[cfg(test)]
mod tests;

const SUBDIVISIONS_PER_CELL: usize = 2;
const FADE_INNER_RADIUS: f32 = 0.25;
const FADE_OUTER_RADIUS: f32 = 1.0;
const MIN_VISIBLE_ALPHA: f32 = 0.002;

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let span = (edge1 - edge0).max(1e-5);
    let t = ((x - edge0) / span).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn radial_segment_alpha(
    mx: f32,
    my: f32,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    base_alpha: f32,
) -> f32 {
    let r = ((mx - cx) / rx).hypot((my - cy) / ry);
    (1.0 - smoothstep(FADE_INNER_RADIUS, FADE_OUTER_RADIUS, r)) * base_alpha
}

pub(crate) fn grid_svg_markup(
    cols: usize,
    rows: usize,
    cell: f32,
    stroke_rgb: &str,
    base_alpha: f32,
) -> String {
    let w = cols as f32 * cell;
    let h = rows as f32 * cell;
    let cx = w * 0.5;
    let cy = h * 0.5;
    let rx = cx.max(1.0);
    let ry = cy.max(1.0);
    let step = cell / SUBDIVISIONS_PER_CELL as f32;

    let mut markup = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\">\
         <g stroke=\"{stroke_rgb}\" stroke-width=\"1\">"
    );

    let v_segs = rows * SUBDIVISIONS_PER_CELL;
    for col in 0..=cols {
        let x = col as f32 * cell + 0.5;
        for seg in 0..v_segs {
            let y0 = seg as f32 * step;
            let y1 = (seg + 1) as f32 * step;
            let alpha = radial_segment_alpha(x, (y0 + y1) * 0.5, cx, cy, rx, ry, base_alpha);
            if alpha >= MIN_VISIBLE_ALPHA {
                markup.push_str(&format!(
                    "<line x1=\"{x}\" y1=\"{y0}\" x2=\"{x}\" y2=\"{y1}\" stroke-opacity=\"{alpha:.4}\"/>"
                ));
            }
        }
    }

    let h_segs = cols * SUBDIVISIONS_PER_CELL;
    for row in 0..=rows {
        let y = row as f32 * cell + 0.5;
        for seg in 0..h_segs {
            let x0 = seg as f32 * step;
            let x1 = (seg + 1) as f32 * step;
            let alpha = radial_segment_alpha((x0 + x1) * 0.5, y, cx, cy, rx, ry, base_alpha);
            if alpha >= MIN_VISIBLE_ALPHA {
                markup.push_str(&format!(
                    "<line x1=\"{x0}\" y1=\"{y}\" x2=\"{x1}\" y2=\"{y}\" stroke-opacity=\"{alpha:.4}\"/>"
                ));
            }
        }
    }

    markup.push_str("</g></svg>");
    markup
}

fn grid_svg(cols: usize, rows: usize, cell: f32, stroke_rgb: &str, base_alpha: f32) -> ImageSrc {
    svg_data_uri(&grid_svg_markup(cols, rows, cell, stroke_rgb, base_alpha))
}

/// Renders a radial-faded hairline grid behind a centered demo stage.
pub fn stage_grid(cols: usize, rows: usize, cell: f32, y_offset: f32) -> impl IntoElement {
    let w = cols as f32 * cell;
    let h = rows as f32 * cell;
    let light_uri = grid_svg(cols, rows, cell, "#000000", 0.10);
    let dark_uri = grid_svg(cols, rows, cell, "#ffffff", 0.10);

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
