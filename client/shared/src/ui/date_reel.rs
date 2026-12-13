//! Multi-column drum wheel date & time picker (`GlassDateReel`) behind a flat selection band.

mod calendar;

#[cfg(test)]
mod tests;

use std::rc::Rc;

use nsh_core::keymap::When;
use nsh_core::{
    AccessibilityActionDef, AccessibilityValue, TouchEvent, TouchPhase, WheelDelta, prelude::*,
};

use self::calendar::short_month_name;
use crate::kernel::date_reel::{column_entry_value, year_column_index, year_span_count};
use crate::motion::{SpringSpec, animate_raw_spring, animate_spring, rubber_band};
use crate::tokens::{foreground, muted_foreground, text_body_sm};

pub use self::calendar::{DateReelValue, days_in_month};

const ROW_PT: f32 = 36.0;
const ANGLE_RAD: f32 = 20.0 * std::f32::consts::PI / 180.0;
const RADIUS_ROWS: f32 = 3.36;
const DRUM_RADIUS_PT: f32 = RADIUS_ROWS * ROW_PT;
const WHEEL_HEIGHT_PT: f32 = 2.0 * DRUM_RADIUS_PT;
const DRAG_PT_PER_ROW: f32 = 42.0;
const FRICTION: f32 = 3.0;
const STAGGER_MS: f32 = 70.0;
const VISIBLE_HALF_ROWS: isize = 4;

const SETTLE_SPRING: SpringSpec = SpringSpec {
    omega: 17.5,
    zeta: 1.04,
};
const SET_SPRING: SpringSpec = SpringSpec {
    omega: 12.75,
    zeta: 1.04,
};

/// Visible column set for [`GlassDateReel`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum GlassDateReelMode {
    /// Month, Day, Year, Hour, Minute, (AM/PM) (default).
    #[default]
    Datetime,
    /// Month, Day, Year only.
    Date,
    /// Hour, Minute, (AM/PM) only.
    Time,
}

/// Clock format for the hour column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
#[non_exhaustive]
pub enum HourCycle {
    /// 12-hour clock with `AM` / `PM` column (default).
    #[default]
    Twelve,
    /// 24-hour clock (`00`..`23`).
    TwentyFour,
}

/// Individual drum column addressable in [`spin_date_reel_column`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateReelColumn {
    /// Month wheel (`1..=12`, cyclic).
    Month,
    /// Day wheel (`1..=days_in_month`, cyclic).
    Day,
    /// Year wheel (`min_year..=max_year`, clamped).
    Year,
    /// Hour wheel (`1..=12` or `0..=23`, cyclic).
    Hour,
    /// Minute wheel (`0..60` stepped by `minute_step`, cyclic).
    Minute,
    /// AM/PM period wheel (clamped).
    DayPeriod,
}

type ColumnKind = DateReelColumn;

/// `Copy` controller for driving [`GlassDateReel`] programmatically (presets, forms, resets).
#[derive(Clone, Copy)]
pub struct DateReelController {
    value: Signal<DateReelValue>,
    programmatic_seq: Signal<u64>,
}

impl DateReelController {
    /// Creates a new controller initialized to `initial`.
    pub fn new(initial: DateReelValue) -> Self {
        Self {
            value: signal(initial.normalized()),
            programmatic_seq: signal(0),
        }
    }

    /// Sets the target date/time value, triggering staggered column settling.
    pub fn set_value(&self, next: DateReelValue) {
        self.value.set(next.normalized());
        self.programmatic_seq.update(|s| *s = s.wrapping_add(1));
    }

    /// Parses an ISO string (`YYYY-MM-DDTHH:MM`, `YYYY-MM-DD`, or `HH:MM`) and drives the reels.
    pub fn set_iso(&self, iso: &str) -> bool {
        let Some(parsed) = DateReelValue::from_iso(iso) else {
            return false;
        };
        self.set_value(parsed);
        true
    }

    /// Returns the current value (tracked).
    pub fn get_value(&self) -> DateReelValue {
        self.value.get()
    }

    /// Returns the current value without subscribing.
    pub fn get_value_untracked(&self) -> DateReelValue {
        self.value.get_untracked()
    }

    /// Returns the current ISO string for `mode` (tracked).
    pub fn get_iso(&self, mode: GlassDateReelMode) -> String {
        self.value.get().to_iso(mode)
    }

    /// Formats a polite readout string for `mode` and `hour_cycle` (tracked).
    pub fn format_polite(&self, mode: GlassDateReelMode, hour_cycle: HourCycle) -> String {
        self.value
            .get()
            .format_polite(mode, hour_cycle == HourCycle::TwentyFour)
    }
}

/// Builder for the Liquid Glass drum-wheel date & time picker (`GlassDateReel`).
#[derive(Clone)]
pub struct GlassDateReel {
    mode: GlassDateReelMode,
    value: Option<Reactive<DateReelValue>>,
    default_value: Option<DateReelValue>,
    controller: Option<DateReelController>,
    minute_step: u8,
    hour_cycle: HourCycle,
    min_year: i32,
    max_year: i32,
    disabled: bool,
    show_readout: bool,
    accessibility_label: SharedString,
    on_change: Option<Rc<dyn Fn(DateReelValue)>>,
}

/// Creates a new [`GlassDateReel`] builder.
pub fn glass_date_reel() -> GlassDateReel {
    GlassDateReel {
        mode: GlassDateReelMode::Datetime,
        value: None,
        default_value: None,
        controller: None,
        minute_step: 1,
        hour_cycle: HourCycle::Twelve,
        min_year: 1926,
        max_year: 2046,
        disabled: false,
        show_readout: false,
        accessibility_label: "Date and time".into(),
        on_change: None,
    }
}

impl GlassDateReel {
    /// Sets column mode (`Datetime`, `Date`, or `Time`).
    pub fn mode(mut self, mode: GlassDateReelMode) -> Self {
        self.mode = mode;
        self
    }

    /// Binds a controlled value.
    pub fn value(mut self, value: impl IntoReactive<DateReelValue>) -> Self {
        self.value = Some(value.into_reactive());
        self
    }

    /// Sets the initial value when uncontrolled.
    pub fn default_value(mut self, value: DateReelValue) -> Self {
        self.default_value = Some(value);
        self
    }

    /// Attaches a [`DateReelController`] for programmatic preset updates.
    pub fn controller(mut self, controller: DateReelController) -> Self {
        self.controller = Some(controller);
        self
    }

    /// Sets minute step increment (`1`, `5`, `10`, `15`, or `30`).
    pub fn minute_step(mut self, step: u8) -> Self {
        self.minute_step = step.max(1);
        self
    }

    /// Sets `12`-hour (`AM/PM`) or `24`-hour clock.
    pub fn hour_cycle(mut self, cycle: HourCycle) -> Self {
        self.hour_cycle = cycle;
        self
    }

    /// Sets minimum selectable year (default `1926`).
    pub fn min_year(mut self, year: i32) -> Self {
        self.min_year = year;
        self
    }

    /// Sets maximum selectable year (default `2046`).
    pub fn max_year(mut self, year: i32) -> Self {
        self.max_year = year;
        self
    }

    /// Disables dragging, wheel, tap-stepping, and keyboard input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Renders a formatted polite readout caption directly below the reels.
    pub fn show_readout(mut self, show: bool) -> Self {
        self.show_readout = show;
        self
    }

    /// Sets the accessible group label.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = label.into();
        self
    }

    /// Registers callback invoked whenever any reel settles on a new value.
    pub fn on_change(mut self, f: impl Fn(DateReelValue) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}

impl IntoElement for GlassDateReel {
    fn into_element(self) -> AnyElement {
        render_date_reel(&self)
    }
}

#[derive(Clone, Copy)]
struct ColumnSpec {
    kind: ColumnKind,
    min: i32,
    count: usize,
    step: i32,
    cyclic: bool,
    width_pt: f32,
    label: &'static str,
}

impl ColumnSpec {
    fn index_of(self, val: DateReelValue, hour_cycle: HourCycle) -> usize {
        if self.kind == ColumnKind::Year {
            return year_column_index(val.year, self.min, self.count);
        }
        let raw = match self.kind {
            ColumnKind::Month => val.month as i32 - self.min,
            ColumnKind::Day => val.day as i32 - self.min,
            ColumnKind::Year => 0,
            ColumnKind::Hour => match hour_cycle {
                HourCycle::Twelve => {
                    let h12 = val.hour % 12;
                    let display = if h12 == 0 { 12 } else { h12 };
                    display as i32 - self.min
                }
                HourCycle::TwentyFour => val.hour as i32 - self.min,
            },
            ColumnKind::Minute => (val.minute as i32 - self.min) / self.step,
            ColumnKind::DayPeriod => i32::from(val.hour >= 12),
        };
        raw.clamp(0, self.count.saturating_sub(1) as i32) as usize
    }

    fn apply_index(
        self,
        mut val: DateReelValue,
        raw_idx: isize,
        hour_cycle: HourCycle,
    ) -> DateReelValue {
        let idx = if self.cyclic {
            raw_idx.rem_euclid(self.count as isize) as i64
        } else {
            raw_idx.clamp(0, self.count.saturating_sub(1) as isize) as i64
        };
        let entry = column_entry_value(self.min, idx, self.step);
        match self.kind {
            ColumnKind::Month => val.month = entry as u8,
            ColumnKind::Day => val.day = entry as u8,
            ColumnKind::Year => val.year = entry,
            ColumnKind::Hour => match hour_cycle {
                HourCycle::Twelve => {
                    let pm = val.hour >= 12;
                    let h12 = entry % 12;
                    val.hour = (h12 + if pm { 12 } else { 0 }) as u8;
                }
                HourCycle::TwentyFour => val.hour = entry as u8,
            },
            ColumnKind::Minute => val.minute = entry as u8,
            ColumnKind::DayPeriod => {
                let h12 = val.hour % 12;
                val.hour = h12 + if entry == 1 { 12 } else { 0 };
            }
        }
        val.normalized()
    }

    fn format_entry(self, raw_idx: isize, hour_cycle: HourCycle) -> Option<String> {
        if !self.cyclic && (raw_idx < 0 || raw_idx >= self.count as isize) {
            return None;
        }
        let idx = raw_idx.rem_euclid(self.count as isize) as i64;
        let v = column_entry_value(self.min, idx, self.step);
        Some(match self.kind {
            ColumnKind::Month => short_month_name(v as u8).to_owned(),
            ColumnKind::Day | ColumnKind::Year => format!("{v}"),
            ColumnKind::Hour => match hour_cycle {
                HourCycle::Twelve => format!("{v}"),
                HourCycle::TwentyFour => format!("{v:02}"),
            },
            ColumnKind::Minute => format!("{v:02}"),
            ColumnKind::DayPeriod => if v == 0 { "AM" } else { "PM" }.to_owned(),
        })
    }
}

/// Advances a single [`DateReelColumn`] by `delta` steps and returns the normalized Gregorian date/time.
pub fn spin_date_reel_column(
    val: DateReelValue,
    column: DateReelColumn,
    delta: isize,
    min_year: i32,
    max_year: i32,
    minute_step: u8,
    hour_cycle: HourCycle,
) -> DateReelValue {
    let norm = val.normalized();
    let (lo_year, hi_year) = if min_year <= max_year {
        (min_year, max_year)
    } else {
        (max_year, min_year)
    };
    let spec = match column {
        DateReelColumn::Month => ColumnSpec {
            kind: ColumnKind::Month,
            min: 1,
            count: 12,
            step: 1,
            cyclic: true,
            width_pt: 52.0,
            label: "Month",
        },
        DateReelColumn::Day => ColumnSpec {
            kind: ColumnKind::Day,
            min: 1,
            count: days_in_month(norm.year, norm.month) as usize,
            step: 1,
            cyclic: true,
            width_pt: 40.0,
            label: "Day",
        },
        DateReelColumn::Year => ColumnSpec {
            kind: ColumnKind::Year,
            min: lo_year,
            count: year_span_count(lo_year, hi_year),
            step: 1,
            cyclic: false,
            width_pt: 62.0,
            label: "Year",
        },
        DateReelColumn::Hour => {
            let (h_min, h_count) = match hour_cycle {
                HourCycle::Twelve => (1, 12),
                HourCycle::TwentyFour => (0, 24),
            };
            ColumnSpec {
                kind: ColumnKind::Hour,
                min: h_min,
                count: h_count,
                step: 1,
                cyclic: true,
                width_pt: 40.0,
                label: "Hour",
            }
        }
        DateReelColumn::Minute => {
            let m_step = (minute_step as usize).clamp(1, 30);
            ColumnSpec {
                kind: ColumnKind::Minute,
                min: 0,
                count: 60_usize.div_ceil(m_step),
                step: m_step as i32,
                cyclic: true,
                width_pt: 42.0,
                label: "Minute",
            }
        }
        DateReelColumn::DayPeriod => ColumnSpec {
            kind: ColumnKind::DayPeriod,
            min: 0,
            count: 2,
            step: 1,
            cyclic: false,
            width_pt: 46.0,
            label: "AM/PM",
        },
    };
    let idx = spec.index_of(norm, hour_cycle) as isize;
    spec.apply_index(norm, idx.saturating_add(delta), hour_cycle)
}

#[derive(Clone, Copy)]
struct DragSession {
    start_y: f32,
    last_y: f32,
    last_t_ms: f64,
    start_idx: isize,
    moved: bool,
}

fn render_date_reel(cfg: &GlassDateReel) -> AnyElement {
    let initial = cfg
        .default_value
        .unwrap_or_else(|| DateReelValue::now_snapped(cfg.minute_step))
        .normalized();
    let ctl = cfg
        .controller
        .unwrap_or_else(|| DateReelController::new(initial));
    if cfg.default_value.is_some() && cfg.controller.is_none() {
        ctl.value.set(initial);
    }

    let controlled_read = cfg.value.clone();
    let is_controlled = cfg.value.is_some();
    let current = computed(move || {
        controlled_read
            .as_ref()
            .map(Reactive::get)
            .unwrap_or_else(|| ctl.value.get())
            .normalized()
    });

    let commit_value: Rc<dyn Fn(DateReelValue)> = Rc::new({
        let on_change = cfg.on_change.clone();
        move |next: DateReelValue| {
            let norm = next.normalized();
            if !is_controlled {
                ctl.value.set(norm);
            }
            if let Some(cb) = &on_change {
                cb(norm);
            }
        }
    });

    let specs = columns_for(
        cfg.mode,
        cfg.hour_cycle,
        cfg.minute_step,
        cfg.min_year,
        cfg.max_year.max(cfg.min_year),
        current,
    );

    let cols_row = view()
        .relative()
        .flex_row()
        .items_center()
        .h(px(WHEEL_HEIGHT_PT))
        .role(AccessibilityRole::Group)
        .label(cfg.accessibility_label.clone())
        .when(cfg.disabled, |v| v.opacity(0.5))
        .child(
            view()
                .absolute()
                .left(px(0.0))
                .right(px(0.0))
                .top(px(WHEEL_HEIGHT_PT * 0.5 - ROW_PT * 0.5))
                .h(px(ROW_PT))
                .rounded(px(12.0))
                .bg(band_bg)
                .pointer_events(PointerEvents::None),
        )
        .children(specs.into_iter().enumerate().map(|(order, spec)| {
            render_column(
                spec,
                order,
                cfg.hour_cycle,
                cfg.disabled,
                current,
                ctl.programmatic_seq,
                Rc::clone(&commit_value),
            )
        }));

    let show_readout = cfg.show_readout;
    let mode = cfg.mode;
    let is_24 = cfg.hour_cycle == HourCycle::TwentyFour;

    view()
        .flex_col()
        .items_center()
        .gap_3()
        .child(cols_row)
        .child(when(
            move || show_readout,
            move || {
                text(move || current.get().format_polite(mode, is_24))
                    .map(text_body_sm)
                    .text_color(muted_foreground)
            },
        ))
        .into_element()
}

fn columns_for(
    mode: GlassDateReelMode,
    hour_cycle: HourCycle,
    minute_step: u8,
    min_year: i32,
    max_year: i32,
    current: Memo<DateReelValue>,
) -> Vec<ColumnSpec> {
    let mut cols = Vec::new();
    if matches!(mode, GlassDateReelMode::Datetime | GlassDateReelMode::Date) {
        cols.push(ColumnSpec {
            kind: ColumnKind::Month,
            min: 1,
            count: 12,
            step: 1,
            cyclic: true,
            width_pt: 52.0,
            label: "Month",
        });
        let days_count = days_in_month(
            untracked(|| current.get().year),
            untracked(|| current.get().month),
        ) as usize;
        cols.push(ColumnSpec {
            kind: ColumnKind::Day,
            min: 1,
            count: days_count,
            step: 1,
            cyclic: true,
            width_pt: 40.0,
            label: "Day",
        });
        cols.push(ColumnSpec {
            kind: ColumnKind::Year,
            min: min_year,
            count: year_span_count(min_year, max_year),
            step: 1,
            cyclic: false,
            width_pt: 62.0,
            label: "Year",
        });
    }
    if matches!(mode, GlassDateReelMode::Datetime | GlassDateReelMode::Time) {
        let (h_min, h_count) = match hour_cycle {
            HourCycle::Twelve => (1, 12),
            HourCycle::TwentyFour => (0, 24),
        };
        cols.push(ColumnSpec {
            kind: ColumnKind::Hour,
            min: h_min,
            count: h_count,
            step: 1,
            cyclic: true,
            width_pt: 40.0,
            label: "Hour",
        });
        let m_step = (minute_step as usize).clamp(1, 30);
        let m_count = 60_usize.div_ceil(m_step);
        cols.push(ColumnSpec {
            kind: ColumnKind::Minute,
            min: 0,
            count: m_count,
            step: m_step as i32,
            cyclic: true,
            width_pt: 42.0,
            label: "Minute",
        });
        if hour_cycle == HourCycle::Twelve {
            cols.push(ColumnSpec {
                kind: ColumnKind::DayPeriod,
                min: 0,
                count: 2,
                step: 1,
                cyclic: false,
                width_pt: 46.0,
                label: "AM/PM",
            });
        }
    }
    cols
}

fn render_column(
    spec: ColumnSpec,
    order: usize,
    hour_cycle: HourCycle,
    disabled: bool,
    current: Memo<DateReelValue>,
    programmatic_seq: Signal<u64>,
    commit_value: Rc<dyn Fn(DateReelValue)>,
) -> AnyElement {
    let active_spec = move || {
        if spec.kind == ColumnKind::Day {
            let v = current.get();
            ColumnSpec {
                count: days_in_month(v.year, v.month) as usize,
                ..spec
            }
        } else {
            spec
        }
    };

    let init_idx = spec.index_of(untracked(|| current.get()), hour_cycle) as isize;
    let prev_idx = stored(init_idx);
    let prev_seq = stored(programmatic_seq.get_untracked());
    let offset_rows = animated_value(0.0);
    let focused = signal(false);
    let drag = stored(None::<DragSession>);

    effect(move || {
        let s = active_spec();
        let next_idx = s.index_of(current.get(), hour_cycle) as isize;
        let seq = programmatic_seq.get();
        let is_prog = seq != prev_seq.replace(seq);
        let old = prev_idx.replace(next_idx);
        if old != next_idx && drag.get().is_none() {
            let delta = shortest_delta(old, next_idx, s);
            drive_settle_offset(offset_rows, -delta as f32, order, is_prog);
        }
    });

    setup_column_keys(
        focused,
        disabled,
        spec,
        current,
        hour_cycle,
        Rc::clone(&commit_value),
    );

    render_column_shell(ColumnShellCtx {
        spec,
        hour_cycle,
        disabled,
        current,
        offset_rows,
        focused,
        drag,
        commit_value,
    })
}

struct ColumnShellCtx {
    spec: ColumnSpec,
    hour_cycle: HourCycle,
    disabled: bool,
    current: Memo<DateReelValue>,
    offset_rows: AnimatedValue,
    focused: Signal<bool>,
    drag: Stored<Option<DragSession>>,
    commit_value: Rc<dyn Fn(DateReelValue)>,
}

fn render_column_shell(ctx: ColumnShellCtx) -> AnyElement {
    let ColumnShellCtx {
        spec,
        hour_cycle,
        disabled,
        current,
        offset_rows,
        focused,
        drag,
        commit_value,
    } = ctx;
    let active_spec = move || resolve_active_spec(spec, current);
    let step_by = {
        let commit_value = Rc::clone(&commit_value);
        move |delta: isize| {
            step_column_by(
                disabled,
                active_spec,
                current,
                hour_cycle,
                delta,
                &commit_value,
            )
        }
    };
    let drum_rows = (-VISIBLE_HALF_ROWS..=VISIBLE_HALF_ROWS)
        .map(|k| render_drum_row(k, active_spec, current, hour_cycle, offset_rows, false));
    let lens_rows = (-1_isize..=1)
        .map(|k| render_drum_row(k, active_spec, current, hour_cycle, offset_rows, true));

    view()
        .relative()
        .w(px(spec.width_pt))
        .h(px(WHEEL_HEIGHT_PT))
        .px_1()
        .cursor(if disabled {
            Cursor::Default
        } else {
            Cursor::Grab
        })
        .accessible(true)
        .focusable(!disabled)
        .role(AccessibilityRole::Adjustable)
        .label(spec.label)
        .accessibility_value(move || {
            let s = active_spec();
            let idx = s.index_of(current.get(), hour_cycle) as isize;
            AccessibilityValue {
                text: Some(s.format_entry(idx, hour_cycle).unwrap_or_default().into()),
                ..Default::default()
            }
        })
        .accessibility_actions(vec![
            AccessibilityActionDef {
                name: "increment".into(),
                label: None,
            },
            AccessibilityActionDef {
                name: "decrement".into(),
                label: None,
            },
        ])
        .on_accessibility_action({
            let step = step_by.clone();
            move |name: &str| match name {
                "increment" => step(1),
                "decrement" => step(-1),
                _ => {}
            }
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_wheel(move |e: &WheelEvent| {
            if !disabled {
                let dy = match e.delta {
                    WheelDelta::Points(p) => p.y.0,
                    WheelDelta::Lines(l) => l.y * 16.0,
                };
                let steps = (dy / 40.0).round() as isize;
                if steps != 0 {
                    step_by(steps);
                }
            }
        })
        .on_touch(move |e: &TouchEvent| {
            handle_column_touch(
                e,
                &ColumnTouchCtx {
                    disabled,
                    active_spec: &active_spec,
                    hour_cycle,
                    current,
                    drag,
                    offset_rows,
                    commit_value: commit_value.as_ref(),
                },
            );
        })
        .child(drum_layer_view(drum_rows))
        .child(lens_layer_view(lens_rows))
        .into_element()
}

fn resolve_active_spec(spec: ColumnSpec, current: Memo<DateReelValue>) -> ColumnSpec {
    if spec.kind == ColumnKind::Day {
        let v = current.get();
        ColumnSpec {
            count: days_in_month(v.year, v.month) as usize,
            ..spec
        }
    } else {
        spec
    }
}

fn step_column_by(
    disabled: bool,
    active_spec: impl Fn() -> ColumnSpec,
    current: Memo<DateReelValue>,
    hour_cycle: HourCycle,
    delta: isize,
    commit_value: &Rc<dyn Fn(DateReelValue)>,
) {
    if disabled {
        return;
    }
    let s = untracked(active_spec);
    let now_val = untracked(|| current.get());
    let idx = s.index_of(now_val, hour_cycle) as isize;
    commit_value(s.apply_index(now_val, idx + delta, hour_cycle));
}

fn drum_layer_view(rows: impl Iterator<Item = AnyElement>) -> AnyElement {
    view()
        .absolute()
        .top(px(0.0))
        .left(px(0.0))
        .right(px(0.0))
        .bottom(px(0.0))
        .pointer_events(PointerEvents::None)
        .children(rows)
        .into_element()
}

fn lens_layer_view(rows: impl Iterator<Item = AnyElement>) -> AnyElement {
    view()
        .absolute()
        .top(px(WHEEL_HEIGHT_PT * 0.5 - ROW_PT * 0.5))
        .left(px(0.0))
        .right(px(0.0))
        .h(px(ROW_PT))
        .overflow_hidden()
        .pointer_events(PointerEvents::None)
        .children(rows)
        .into_element()
}

fn render_drum_row(
    k: isize,
    active_spec: impl Fn() -> ColumnSpec + 'static,
    current: Memo<DateReelValue>,
    hour_cycle: HourCycle,
    offset_rows: AnimatedValue,
    in_band: bool,
) -> AnyElement {
    let theta = k as f32 * ANGLE_RAD;
    let cos_t = theta.cos();
    let base_y = DRUM_RADIUS_PT * theta.sin();
    let depth = 4.0 * DRUM_RADIUS_PT;
    let persp = depth / (depth + DRUM_RADIUS_PT * (1.0 - cos_t));
    let base_opacity = if in_band {
        1.0
    } else {
        cos_t.max(0.0).powf(1.5)
    };
    let scale_val = (persp * cos_t).max(0.45);

    let step_y = DRUM_RADIUS_PT * ANGLE_RAD.sin();
    let anim_y = offset_rows.mul(step_y);
    let top_origin = if in_band {
        0.0
    } else {
        WHEEL_HEIGHT_PT * 0.5 - ROW_PT * 0.5
    };

    view()
        .absolute()
        .top(px(top_origin + base_y))
        .left(px(0.0))
        .right(px(0.0))
        .h(px(ROW_PT))
        .items_center()
        .justify_center()
        .opacity(base_opacity)
        .bind_translate_y(&anim_y)
        .scale(scale_val)
        .child(
            text(move || {
                let s = active_spec();
                let center_idx = s.index_of(current.get(), hour_cycle) as isize;
                s.format_entry(center_idx + k, hour_cycle)
                    .unwrap_or_default()
            })
            .text_size(px(18.0))
            .font_weight(if in_band {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            })
            .text_color(move || {
                if in_band {
                    foreground()
                } else {
                    muted_foreground()
                }
            }),
        )
        .into_element()
}

fn setup_column_keys(
    focused: Signal<bool>,
    disabled: bool,
    spec: ColumnSpec,
    current: Memo<DateReelValue>,
    hour_cycle: HourCycle,
    commit_value: Rc<dyn Fn(DateReelValue)>,
) {
    effect(move || {
        if !focused.get() || disabled {
            return;
        }
        let bind_delta = |key: &str, delta: isize| {
            let commit = Rc::clone(&commit_value);
            on_key_with(
                key,
                KeyOptions {
                    when: When::NotEditing,
                    repeat: true,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| {
                    let now_val = current.get_untracked();
                    let s = if spec.kind == ColumnKind::Day {
                        ColumnSpec {
                            count: days_in_month(now_val.year, now_val.month) as usize,
                            ..spec
                        }
                    } else {
                        spec
                    };
                    let idx = s.index_of(now_val, hour_cycle) as isize;
                    commit(s.apply_index(now_val, idx + delta, hour_cycle));
                },
            );
        };
        bind_delta("up", 1);
        bind_delta("down", -1);
        bind_delta("pageup", if spec.kind == ColumnKind::Year { 5 } else { 3 });
        bind_delta(
            "pagedown",
            if spec.kind == ColumnKind::Year {
                -5
            } else {
                -3
            },
        );
    });
}

struct ColumnTouchCtx<'a> {
    disabled: bool,
    active_spec: &'a dyn Fn() -> ColumnSpec,
    hour_cycle: HourCycle,
    current: Memo<DateReelValue>,
    drag: Stored<Option<DragSession>>,
    offset_rows: AnimatedValue,
    commit_value: &'a dyn Fn(DateReelValue),
}

fn handle_column_touch(e: &TouchEvent, ctx: &ColumnTouchCtx<'_>) {
    let ColumnTouchCtx {
        disabled,
        active_spec,
        hour_cycle,
        current,
        drag,
        offset_rows,
        commit_value,
    } = *ctx;
    if disabled {
        return;
    }
    let Some(pt) = e.points.first() else {
        return;
    };
    let y = pt.page.y.0;
    let s = untracked(active_spec);
    let now_val = untracked(|| current.get());

    match e.phase {
        TouchPhase::Start => {
            let idx = s.index_of(now_val, hour_cycle) as isize;
            drag.replace(Some(DragSession {
                start_y: y,
                last_y: y,
                last_t_ms: e.timestamp,
                start_idx: idx,
                moved: false,
            }));
        }
        TouchPhase::Move => {
            let Some(mut d) = drag.get() else {
                return;
            };
            let dy = y - d.start_y;
            if dy.abs() >= 4.0 {
                d.moved = true;
            }
            let raw_rows = d.start_idx as f32 - dy / DRAG_PT_PER_ROW;
            let clamped = if s.cyclic {
                raw_rows
            } else {
                let last = (s.count.saturating_sub(1)) as f32;
                if raw_rows < 0.0 {
                    -rubber_band(-raw_rows, 3.0, 0.5)
                } else if raw_rows > last {
                    last + rubber_band(raw_rows - last, 3.0, 0.5)
                } else {
                    raw_rows
                }
            };
            let cur_idx = s.index_of(now_val, hour_cycle) as f32;
            offset_rows.set(clamped - cur_idx);
            d.last_y = y;
            d.last_t_ms = e.timestamp;
            drag.replace(Some(d));
        }
        TouchPhase::End => {
            let Some(d) = drag.replace(None) else {
                return;
            };
            if !d.moved {
                let local_y = pt.location.y.0 - WHEEL_HEIGHT_PT * 0.5;
                let ratio = (local_y / DRUM_RADIUS_PT).clamp(-1.0, 1.0);
                let tap_rows = (ratio.asin() / ANGLE_RAD).round() as isize;
                let target = d.start_idx + tap_rows;
                let next = s.apply_index(now_val, target, hour_cycle);
                commit_value(next);
                offset_rows.set(-tap_rows as f32);
                animate_spring(&offset_rows, 0.0, SETTLE_SPRING);
                return;
            }
            let dt_s = ((e.timestamp - d.last_t_ms) / 1000.0).max(0.008) as f32;
            let vel_rows = -((y - d.last_y) / DRAG_PT_PER_ROW) / dt_s;
            let raw_rows = d.start_idx as f32 - (y - d.start_y) / DRAG_PT_PER_ROW;
            let target = (raw_rows + vel_rows / FRICTION).round() as isize;
            let next = s.apply_index(now_val, target, hour_cycle);
            let landed_idx = s.index_of(next, hour_cycle) as isize;
            commit_value(next);
            offset_rows.set(raw_rows - landed_idx as f32);
            animate_spring(&offset_rows, 0.0, SETTLE_SPRING);
        }
        TouchPhase::Cancel => {
            drag.replace(None);
            animate_spring(&offset_rows, 0.0, SETTLE_SPRING);
        }
    }
}

fn shortest_delta(old_idx: isize, new_idx: isize, spec: ColumnSpec) -> isize {
    if !spec.cyclic || spec.count == 0 {
        return new_idx - old_idx;
    }
    let n = spec.count as isize;
    let mut d = (new_idx - old_idx).rem_euclid(n);
    if d > n / 2 {
        d -= n;
    }
    d
}

fn drive_settle_offset(offset: AnimatedValue, start_rows: f32, order: usize, programmatic: bool) {
    if reduce_motion() {
        offset.set(0.0);
        return;
    }
    offset.set(start_rows);
    let spec = if programmatic {
        SET_SPRING
    } else {
        SETTLE_SPRING
    };
    let wait_ms = if programmatic {
        order as f32 * STAGGER_MS
    } else {
        0.0
    };
    if wait_ms > 0.0 {
        let seq = Animation::sequence([
            Animation::delay(wait_ms),
            Animation::spring(&offset, 0.0, spec.to_spring()),
        ]);
        drop(seq.start());
    } else {
        animate_raw_spring(&offset, 0.0, spec.to_spring());
    }
}

fn band_bg() -> AdaptiveColor {
    AdaptiveColor::new(rgba(0x0000000d), rgba(0xffffff1a))
}
