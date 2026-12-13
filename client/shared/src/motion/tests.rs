use super::*;

#[test]
fn spring_conversion_matches_omega_and_zeta() {
    let press = PRESS.to_spring();
    assert!((press.stiffness - 256.0).abs() < 0.01);
    assert!((press.damping - 19.2).abs() < 0.01);
    assert!((press.mass - 1.0).abs() < 0.001);

    let hover_x = HOVER_X.to_spring();
    assert!((hover_x.stiffness - 289.0).abs() < 0.01);
    assert!((hover_x.damping - 14.28).abs() < 0.02);

    let hover_y = HOVER_Y.to_spring();
    assert!((hover_y.stiffness - 144.0).abs() < 0.01);
    assert!((hover_y.damping - 8.16).abs() < 0.02);
}

#[test]
fn all_presets_settle_finitely() {
    let specs = [
        PRESS,
        HOVER_X,
        HOVER_Y,
        DROPLET_OUT,
        DROPLET_IN,
        BUD_BODY,
        BUD_OUT,
        BUD_IN,
        SLIDE,
        DRAG,
        LIGHT_RISE,
        LIGHT_FADE,
        GLOW_RISE,
        GLOW_RISE_SMALL,
        GLOW_FADE,
        PULL_RELEASE,
        GOOEY_OPEN,
        GOOEY_CLOSE,
        MORPH_OPEN,
        MORPH_CROSS,
    ];
    for spec in specs {
        let ms = spec.to_spring().settle_ms();
        assert!(
            ms > 0.0 && ms < 5000.0,
            "unexpected settle_ms {ms} for {spec:?}"
        );
    }
}

#[test]
fn rubber_band_is_monotonic_and_bounded() {
    assert_eq!(rubber_band(0.0, 10.0, 0.55), 0.0);
    assert_eq!(rubber_band(50.0, 0.0, 0.55), 0.0);
    let near = rubber_band(4.0, 10.0, 0.55);
    let far = rubber_band(400.0, 10.0, 0.55);
    assert!(near > 0.0 && near < far && far < 10.0);
    assert!((rubber_band(-20.0, 10.0, 0.55) + rubber_band(20.0, 10.0, 0.55)).abs() < 1e-5);
}

#[test]
fn tempo_round_trip_scales_gooey_springs() {
    set_glass_tempo(GlassTempo::Default);
    assert_eq!(glass_tempo(), GlassTempo::Default);
    let slow_k = gooey_open_spring().stiffness;
    set_glass_tempo(GlassTempo::Quick);
    assert_eq!(glass_tempo(), GlassTempo::Quick);
    assert!(gooey_open_spring().stiffness > slow_k * 4.0);
    set_glass_tempo(GlassTempo::Default);
}
