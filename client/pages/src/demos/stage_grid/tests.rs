use nsh_core::svg;

use super::{grid_svg_markup, radial_segment_alpha};

#[test]
fn grid_svg_contains_no_mask_and_parses_cleanly() {
    for (cols, rows) in [(13, 7), (13, 9), (15, 13)] {
        let light = grid_svg_markup(cols, rows, 40.0, "#000000", 0.10);
        let dark = grid_svg_markup(cols, rows, 40.0, "#ffffff", 0.10);
        for markup in [&light, &dark] {
            assert!(!markup.contains("<mask"), "unexpected <mask in SVG");
            assert!(
                !markup.contains("mask="),
                "unexpected mask= attribute in SVG"
            );
            assert!(markup.contains("<line "), "expected line segments in SVG");
            assert!(
                markup.contains("stroke-opacity="),
                "expected per-segment stroke-opacity in SVG"
            );
            assert!(
                svg::drawing(markup).is_ok(),
                "expected nsh_core::svg::drawing to parse stage grid cleanly"
            );
        }
    }
}

#[test]
fn radial_segment_alpha_fades_smoothly_to_zero_at_edges() {
    let cx = 260.0;
    let cy = 140.0;
    let rx = 260.0;
    let ry = 140.0;
    let center = radial_segment_alpha(cx, cy, cx, cy, rx, ry, 0.10);
    let mid = radial_segment_alpha(cx + 150.0, cy, cx, cy, rx, ry, 0.10);
    let edge = radial_segment_alpha(0.5, cy, cx, cy, rx, ry, 0.10);
    let corner = radial_segment_alpha(0.5, 0.5, cx, cy, rx, ry, 0.10);

    assert!((center - 0.10).abs() < 1e-4);
    assert!(mid > 0.01 && mid < center);
    assert!(edge < 0.002);
    assert_eq!(corner, 0.0);
}
