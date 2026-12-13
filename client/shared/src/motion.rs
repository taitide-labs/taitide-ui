//! Native 120fps spring presets, tempo state, and reduced-motion helpers.

use std::sync::atomic::{AtomicU8, Ordering};

use nsh_core::prelude::*;

#[cfg(test)]
mod tests;

/// Natural frequency (`omega`, rad/s) and damping ratio (`zeta`) of a Liquid Glass spring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringSpec {
    /// Natural angular frequency in radians per second.
    pub omega: f32,
    /// Damping ratio (`< 1` bounces, `1` critically damped).
    pub zeta: f32,
}

impl SpringSpec {
    /// Converts `(omega, zeta)` into an NSH native [`Spring`] (`k = omega^2`, `c = 2*zeta*omega`, `m = 1`).
    pub fn to_spring(self) -> Spring {
        spring_omega_zeta(self.omega, self.zeta)
    }

    /// Scales natural frequency by `pace` while preserving damping ratio.
    pub fn scaled(self, pace: f32) -> Self {
        Self {
            omega: self.omega * pace,
            zeta: self.zeta,
        }
    }
}

/// Converts `(omega, zeta)` into an NSH native [`Spring`] with unit mass.
pub fn spring_omega_zeta(omega: f32, zeta: f32) -> Spring {
    Spring::from_stiffness(omega * omega).damping_ratio(zeta)
}

/// Button press swell and slider/switch/checkbox lens morph (`SPRINGS.press`).
pub const PRESS: SpringSpec = SpringSpec {
    omega: 16.0,
    zeta: 0.60,
};

/// Hover liquid width wobble (`SPRINGS.hoverX`).
pub const HOVER_X: SpringSpec = SpringSpec {
    omega: 17.0,
    zeta: 0.42,
};

/// Hover liquid height wobble, out of phase with [`HOVER_X`] (`SPRINGS.hoverY`).
pub const HOVER_Y: SpringSpec = SpringSpec {
    omega: 12.0,
    zeta: 0.34,
};

/// ActionButton droplet separating from the pill body (`SPRINGS.dropletOut`).
pub const DROPLET_OUT: SpringSpec = SpringSpec {
    omega: 5.0,
    zeta: 0.72,
};

/// ActionButton droplet melting back into the pill body (`SPRINGS.dropletIn`).
pub const DROPLET_IN: SpringSpec = SpringSpec {
    omega: 13.0,
    zeta: 0.70,
};

/// Search bar body pulling back while budding droplets (`SPRINGS.budBody`).
pub const BUD_BODY: SpringSpec = SpringSpec {
    omega: 9.0,
    zeta: 0.60,
};

/// Chain droplet budding outward (`SPRINGS.budOut`).
pub const BUD_OUT: SpringSpec = SpringSpec {
    omega: 10.8,
    zeta: 0.75,
};

/// Chain droplet snapping back in (`SPRINGS.budIn`).
pub const BUD_IN: SpringSpec = SpringSpec {
    omega: 31.46,
    zeta: 1.00,
};

/// Tabs and segmented lens gliding to the newly selected option (`SPRINGS.slide`).
pub const SLIDE: SpringSpec = SpringSpec {
    omega: 14.0,
    zeta: 0.75,
};

/// Dragged slider/lens tracking the pointer (`SPRINGS.drag`).
pub const DRAG: SpringSpec = SpringSpec {
    omega: 40.0,
    zeta: 0.999,
};

/// Pointer `LIGHT` onset (`LIGHT.rise = 0.24`, `riseBounce = 0.2`).
pub const LIGHT_RISE: SpringSpec = SpringSpec {
    omega: 26.179_94,
    zeta: 0.80,
};

/// Pointer `LIGHT` release fade (`LIGHT.fade = 0.42`, critically damped).
pub const LIGHT_FADE: SpringSpec = SpringSpec {
    omega: 14.959_966,
    zeta: 1.00,
};

/// Press `GLOW` onset on standard controls (`GLOW.riseSpeed = 60`).
pub const GLOW_RISE: SpringSpec = SpringSpec {
    omega: 60.0,
    zeta: 1.00,
};

/// Press `GLOW` onset on compact icon controls (`GLOW_SMALL.riseSpeed = 24`).
pub const GLOW_RISE_SMALL: SpringSpec = SpringSpec {
    omega: 24.0,
    zeta: 1.00,
};

/// Press `GLOW` decay (`GLOW.fadeSpeed = 5.5`).
pub const GLOW_FADE: SpringSpec = SpringSpec {
    omega: 5.5,
    zeta: 1.00,
};

/// Gel spring-back when a rubber-band pulled button is released (`PULL.release = 0.5`, `bounce = 0.42`).
pub const PULL_RELEASE: SpringSpec = SpringSpec {
    omega: 12.566_371,
    zeta: 0.58,
};

/// Gooey popup opening (`GOOEY.openSpeed = 11`).
pub const GOOEY_OPEN: SpringSpec = SpringSpec {
    omega: 11.0,
    zeta: 1.00,
};

/// Gooey popup closing (`GOOEY.closeSpeed = 26`).
pub const GOOEY_CLOSE: SpringSpec = SpringSpec {
    omega: 26.0,
    zeta: 1.00,
};

/// Morphing popup main growth axis (`MORPH.openSpeed = 30`).
pub const MORPH_OPEN: SpringSpec = SpringSpec {
    omega: 30.0,
    zeta: 1.00,
};

/// Morphing popup cross-axis springy follow (`MORPH.crossSpeed = 16`, `crossDamping = 0.58`).
pub const MORPH_CROSS: SpringSpec = SpringSpec {
    omega: 16.0,
    zeta: 0.58,
};

/// Kit motion tempo matching `engine.ts` (`default` vs `quick`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GlassTempo {
    /// Original showcase motion speeds.
    #[default]
    Default,
    /// Faster interface tempo (popups settle within 250ms open / 200ms close).
    Quick,
}

static TEMPO_STATE: AtomicU8 = AtomicU8::new(0);

/// Returns the current global [`GlassTempo`].
pub fn glass_tempo() -> GlassTempo {
    if TEMPO_STATE.load(Ordering::Relaxed) == 1 {
        GlassTempo::Quick
    } else {
        GlassTempo::Default
    }
}

/// Sets the global [`GlassTempo`].
pub fn set_glass_tempo(tempo: GlassTempo) {
    let encoded = match tempo {
        GlassTempo::Default => 0,
        GlassTempo::Quick => 1,
    };
    TEMPO_STATE.store(encoded, Ordering::Relaxed);
}

/// Returns the popup stretch open spring adjusted for the active [`GlassTempo`].
pub fn gooey_open_spring() -> Spring {
    match glass_tempo() {
        GlassTempo::Default => GOOEY_OPEN.to_spring(),
        GlassTempo::Quick => GOOEY_OPEN.scaled(2.12).to_spring(),
    }
}

/// Returns the popup stretch close spring adjusted for the active [`GlassTempo`].
pub fn gooey_close_spring() -> Spring {
    match glass_tempo() {
        GlassTempo::Default => GOOEY_CLOSE.to_spring(),
        GlassTempo::Quick => GOOEY_CLOSE.scaled(1.12).to_spring(),
    }
}

/// Drives `value` toward `target` using `spec`, snapping immediately when `reduce_motion()` is active.
pub fn animate_spring(value: &AnimatedValue, target: f32, spec: SpringSpec) {
    if reduce_motion() {
        value.set(target);
    } else {
        drop(value.spring(target, spec.to_spring()));
    }
}

/// Drives `value` toward `target` with a raw [`Spring`], snapping immediately under reduced motion.
pub fn animate_raw_spring(value: &AnimatedValue, target: f32, spring: Spring) {
    if reduce_motion() {
        value.set(target);
    } else {
        drop(value.spring(target, spring));
    }
}

/// Drives `value` toward `target` over `ms` milliseconds, snapping immediately under reduced motion.
pub fn animate_timing(value: &AnimatedValue, target: f32, ms: f32, easing: Easing) {
    if reduce_motion() {
        value.set(target);
    } else {
        drop(value.timing(target, ms, easing));
    }
}

/// Rubber-band drag mapping (`engine.ts:rubberBand`): tracks 1:1 near zero and asymptotically approaches `limit`.
pub fn rubber_band(offset: f32, limit: f32, resistance: f32) -> f32 {
    if limit <= 0.0 {
        return 0.0;
    }
    offset.signum() * limit * (1.0 - 1.0 / ((offset.abs() * resistance) / limit + 1.0))
}
