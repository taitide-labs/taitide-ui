use std::time::{Duration, UNIX_EPOCH};

use nsh_core::time::Clock;
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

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
    assert!((rubber_band(10.0, 10.0, 1.0) - 5.0).abs() < 1e-5);
    assert!((rubber_band(-10.0, 10.0, 1.0) + 5.0).abs() < 1e-5);
    assert!((rubber_band(10.0, 10.0, 2.0) - (20.0 / 3.0)).abs() < 1e-4);
    assert!((rubber_band(10.0, 20.0, 1.0) - (20.0 / 3.0)).abs() < 1e-4);
    let near = rubber_band(4.0, 10.0, 0.55);
    let far = rubber_band(400.0, 10.0, 0.55);
    assert!(near > 0.0 && near < far && far < 10.0);
    assert!((rubber_band(-20.0, 10.0, 0.55) + rubber_band(20.0, 10.0, 0.55)).abs() < 1e-5);
}

#[test]
fn tempo_round_trip_scales_gooey_springs() {
    set_glass_tempo(GlassTempo::Default);
    assert_eq!(glass_tempo(), GlassTempo::Default);
    let slow_open_k = gooey_open_spring().stiffness;
    let slow_close_k = gooey_close_spring().stiffness;
    set_glass_tempo(GlassTempo::Quick);
    assert_eq!(glass_tempo(), GlassTempo::Quick);
    assert!(gooey_open_spring().stiffness > slow_open_k * 4.0);
    assert!((gooey_close_spring().stiffness - slow_close_k * 1.12 * 1.12).abs() < 0.05);
    set_glass_tempo(GlassTempo::Default);
}

#[component]
fn MotionSnapHost() -> impl IntoElement {
    let a = animated_value(0.0);
    let b = animated_value(0.0);
    let c = animated_value(0.0);
    let readout = signal(String::from("init"));

    view().child(text(move || readout.get())).child(
        view()
            .role(AccessibilityRole::Button)
            .test_id("drive-motion")
            .on_press(move || {
                animate_spring(&a, 12.0, PRESS);
                animate_raw_spring(&b, 24.0, GOOEY_CLOSE.to_spring());
                animate_timing(&c, 36.0, 240.0, Easing::Linear);
                spawn(async move {
                    let va = a.value().await;
                    let vb = b.value().await;
                    let vc = c.value().await;
                    readout.set(format!("{va:.0},{vb:.0},{vc:.0}"));
                });
            })
            .child(text("Drive")),
    )
}

#[test]
fn reduce_motion_snaps_all_animation_helpers_immediately() {
    let mut config = EngineConfig::new(windowed_root::<MotionSnapHost>());
    config.clock = Clock::manual(UNIX_EPOCH + Duration::from_secs(1_797_000_000));
    config.environment.reduce_motion = true;
    let mut app = Headless::start(config).unwrap();
    app.wait_for("init").unwrap();
    app.press("id:drive-motion").unwrap();
    app.run_for(Duration::from_millis(1)).unwrap();
    assert!(app.shows("12,24,36"));
}
