//! Pure DMMF state machine and track-containment geometry for `GlassSlideToConfirm`.

/// Minimum normalized progress required for a high-velocity flick confirmation.
pub const FLICK_MIN_PROGRESS: f32 = 0.5;
/// Minimum horizontal flick velocity in points/second to confirm early.
pub const FLICK_MIN_VELOCITY: f32 = 600.0;

/// Lifecycle state of a slide-to-confirm control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SlideConfirmPhase {
    /// Resting at start, ready to drag.
    #[default]
    Idle,
    /// Action running after crossing confirmation threshold.
    Pending,
    /// Confirmed at the end; stays locked until reset elapses.
    Success,
}

/// Complete pure state for [`SlideConfirmKernel`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlideConfirmState {
    /// Current lifecycle phase.
    pub phase: SlideConfirmPhase,
    /// Monotonic generation guarding stale pending/reset timers.
    pub run_id: u64,
    /// Visual thumb offset in points, strictly clamped within `0.0..=max_travel`.
    pub thumb_offset_x: f32,
    /// Maximum legal thumb travel in points (`>= 0.0`).
    pub max_travel: f32,
}

impl SlideConfirmState {
    /// Creates an idle slide state initialized for `(track_width, thumb_width, inset)`.
    pub fn new(track_width: f32, thumb_width: f32, inset: f32) -> Self {
        Self {
            phase: SlideConfirmPhase::Idle,
            run_id: 0,
            thumb_offset_x: 0.0,
            max_travel: compute_max_travel(track_width, thumb_width, inset),
        }
    }
}

/// Configuration parameters for slide confirmation transitions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlideConfirmConfig {
    /// Completion progress threshold (`0.4..=1.0`, default `0.9`).
    pub threshold: f32,
    /// Optional pending spinner duration in milliseconds (`0` skips pending).
    pub duration_ms: u64,
    /// Optional auto-reset delay in milliseconds (`0` stays locked).
    pub reset_after_ms: u64,
    /// Disables user drag and activation events.
    pub disabled: bool,
}

impl Default for SlideConfirmConfig {
    fn default() -> Self {
        Self {
            threshold: 0.9,
            duration_ms: 0,
            reset_after_ms: 0,
            disabled: false,
        }
    }
}

/// Domain events accepted by [`SlideConfirmKernel::transition`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SlideConfirmEvent {
    /// Track layout measured `(track_width, thumb_width, inset)`.
    Resize {
        /// Total track width in points.
        track_width: f32,
        /// Thumb width in points.
        thumb_width: f32,
        /// Inner track padding on each horizontal side in points.
        inset: f32,
    },
    /// Pointer drag updated with raw horizontal delta `raw_dx`.
    DragMove {
        /// Unbounded pointer translation X in points.
        raw_dx: f32,
    },
    /// Pointer drag released or cancelled.
    DragEnd {
        /// Final raw horizontal translation in points.
        raw_dx: f32,
        /// Horizontal release velocity in points/second.
        velocity_x: f32,
        /// Whether the gesture was cancelled by the system.
        cancelled: bool,
    },
    /// Direct keyboard or accessibility activation.
    Activate,
    /// Pending timer elapsed for `run_id`.
    PendingElapsed {
        /// Generation identifier captured when pending started.
        run_id: u64,
    },
    /// Auto-reset timer elapsed for `run_id`.
    ResetElapsed {
        /// Generation identifier captured when success landed.
        run_id: u64,
    },
}

/// Side effects requested by [`SlideConfirmKernel::transition`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SlideConfirmEffect {
    /// Animate thumb back to `0.0` and restore resting frost.
    SnapHome,
    /// Animate thumb to `target_x` (equal to `max_travel`).
    SnapToEnd {
        /// Clamped end offset in points.
        target_x: f32,
    },
    /// Schedule `PendingElapsed { run_id }` after `duration_ms`.
    SchedulePending {
        /// Generation token for cancellation.
        run_id: u64,
        /// Delay in milliseconds.
        duration_ms: u64,
    },
    /// Emit confirmation callback and trigger success glow pulse.
    NotifyConfirm,
    /// Schedule `ResetElapsed { run_id }` after `reset_after_ms`.
    ScheduleReset {
        /// Generation token for cancellation.
        run_id: u64,
        /// Delay in milliseconds.
        reset_after_ms: u64,
    },
    /// Emit reset callback after returning to idle.
    NotifyReset,
}

/// Pure transition output bundling the next state and up to three ordered effects.
#[derive(Debug, Clone, PartialEq)]
pub struct SlideConfirmTransition {
    /// Updated state after applying the event.
    pub state: SlideConfirmState,
    /// Ordered side effects for the imperative shell to execute.
    pub effects: Vec<SlideConfirmEffect>,
}

/// Pure DMMF transition engine for `GlassSlideToConfirm`.
pub struct SlideConfirmKernel;

impl SlideConfirmKernel {
    /// Applies `event` to `state` under `cfg` and returns the next state plus effects.
    pub fn transition(
        mut state: SlideConfirmState,
        event: SlideConfirmEvent,
        cfg: SlideConfirmConfig,
    ) -> SlideConfirmTransition {
        let mut effects = Vec::new();
        match event {
            SlideConfirmEvent::Resize {
                track_width,
                thumb_width,
                inset,
            } => {
                state.max_travel = compute_max_travel(track_width, thumb_width, inset);
                state.thumb_offset_x = match state.phase {
                    SlideConfirmPhase::Idle => {
                        clamp_thumb_offset(state.thumb_offset_x, state.max_travel)
                    }
                    SlideConfirmPhase::Pending | SlideConfirmPhase::Success => state.max_travel,
                };
            }
            SlideConfirmEvent::DragMove { raw_dx } => {
                if !cfg.disabled && state.phase == SlideConfirmPhase::Idle {
                    state.thumb_offset_x = clamp_thumb_offset(raw_dx, state.max_travel);
                }
            }
            SlideConfirmEvent::DragEnd {
                raw_dx,
                velocity_x,
                cancelled,
            } => {
                if !cfg.disabled && state.phase == SlideConfirmPhase::Idle {
                    let clamped_dx = clamp_thumb_offset(raw_dx, state.max_travel);
                    if !cancelled
                        && should_confirm_drag(
                            clamped_dx,
                            velocity_x,
                            state.max_travel,
                            cfg.threshold,
                        )
                    {
                        Self::begin_confirm(&mut state, cfg, &mut effects);
                    } else {
                        state.thumb_offset_x = 0.0;
                        effects.push(SlideConfirmEffect::SnapHome);
                    }
                }
            }
            SlideConfirmEvent::Activate => {
                if !cfg.disabled && state.phase == SlideConfirmPhase::Idle {
                    Self::begin_confirm(&mut state, cfg, &mut effects);
                }
            }
            SlideConfirmEvent::PendingElapsed { run_id } => {
                if state.phase == SlideConfirmPhase::Pending && state.run_id == run_id {
                    Self::land_success(&mut state, cfg, &mut effects);
                }
            }
            SlideConfirmEvent::ResetElapsed { run_id } => {
                if state.phase == SlideConfirmPhase::Success && state.run_id == run_id {
                    state.phase = SlideConfirmPhase::Idle;
                    state.thumb_offset_x = 0.0;
                    effects.push(SlideConfirmEffect::SnapHome);
                    effects.push(SlideConfirmEffect::NotifyReset);
                }
            }
        }
        SlideConfirmTransition { state, effects }
    }

    fn begin_confirm(
        state: &mut SlideConfirmState,
        cfg: SlideConfirmConfig,
        effects: &mut Vec<SlideConfirmEffect>,
    ) {
        let next_id = state.run_id.wrapping_add(1);
        state.run_id = next_id;
        state.thumb_offset_x = state.max_travel;
        effects.push(SlideConfirmEffect::SnapToEnd {
            target_x: state.max_travel,
        });
        if cfg.duration_ms == 0 {
            Self::land_success(state, cfg, effects);
        } else {
            state.phase = SlideConfirmPhase::Pending;
            effects.push(SlideConfirmEffect::SchedulePending {
                run_id: next_id,
                duration_ms: cfg.duration_ms,
            });
        }
    }

    fn land_success(
        state: &mut SlideConfirmState,
        cfg: SlideConfirmConfig,
        effects: &mut Vec<SlideConfirmEffect>,
    ) {
        state.phase = SlideConfirmPhase::Success;
        state.thumb_offset_x = state.max_travel;
        effects.push(SlideConfirmEffect::NotifyConfirm);
        if cfg.reset_after_ms > 0 {
            effects.push(SlideConfirmEffect::ScheduleReset {
                run_id: state.run_id,
                reset_after_ms: cfg.reset_after_ms,
            });
        }
    }
}

/// Computes maximum horizontal thumb travel `(track_width - thumb_width - 2 * inset).max(0.0)`.
pub fn compute_max_travel(track_width: f32, thumb_width: f32, inset: f32) -> f32 {
    if !track_width.is_finite() || !thumb_width.is_finite() || !inset.is_finite() {
        return 0.0;
    }
    let raw = f64::from(track_width) - f64::from(thumb_width) - 2.0 * f64::from(inset.max(0.0));
    if raw > 0.0 {
        let clamped = raw.min(f64::from(f32::MAX)) as f32;
        if clamped.is_finite() { clamped } else { 0.0 }
    } else {
        0.0
    }
}

/// Strictly clamps visual thumb offset into `0.0..=max_travel` for every drag delta `(-∞, +∞)`.
pub fn clamp_thumb_offset(raw_dx: f32, max_travel: f32) -> f32 {
    if !raw_dx.is_finite() || !max_travel.is_finite() || max_travel <= 0.0 {
        return 0.0;
    }
    raw_dx.clamp(0.0, max_travel)
}

/// Normalizes horizontal drag `offset` against `max_travel` into `[0.0, 1.0]`.
pub fn slide_progress(offset: f32, max_travel: f32) -> f32 {
    if !offset.is_finite() || !max_travel.is_finite() || max_travel <= 0.0 {
        return 0.0;
    }
    (offset / max_travel).clamp(0.0, 1.0)
}

/// Decides whether a completed drag confirms based on `threshold` or flick velocity.
pub fn should_confirm_drag(
    translation_x: f32,
    velocity_x: f32,
    travel: f32,
    threshold: f32,
) -> bool {
    let progress = slide_progress(translation_x, travel);
    let clamped_threshold = if threshold.is_finite() {
        threshold.clamp(0.4, 1.0)
    } else {
        0.9
    };
    let vel = if velocity_x.is_finite() {
        velocity_x
    } else {
        0.0
    };
    let flick = progress >= FLICK_MIN_PROGRESS && vel >= FLICK_MIN_VELOCITY;
    progress >= clamped_threshold || flick
}
