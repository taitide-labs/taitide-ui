//! Overflow-safe pure calendar and year-range arithmetic for `GlassDateReel`.

/// Computes inclusive year count `(hi - lo + 1)` using `i64` arithmetic without `i32` overflow.
pub fn year_span_count(min_year: i32, max_year: i32) -> usize {
    let (lo, hi) = if min_year <= max_year {
        (min_year, max_year)
    } else {
        (max_year, min_year)
    };
    let span = i64::from(hi) - i64::from(lo) + 1;
    usize::try_from(span).unwrap_or(usize::MAX).max(1)
}

/// Computes the clamped zero-based index of `year` relative to `min_year` without `i32` overflow.
pub fn year_column_index(year: i32, min_year: i32, count: usize) -> usize {
    let diff = i64::from(year) - i64::from(min_year);
    let max_idx = i64::try_from(count.saturating_sub(1)).unwrap_or(i64::MAX);
    diff.clamp(0, max_idx) as usize
}

/// Computes the year value for `min + idx * step` without `i32` overflow or truncation.
pub fn column_entry_value(min: i32, idx: i64, step: i32) -> i32 {
    let offset = idx.saturating_mul(i64::from(step));
    let sum = i64::from(min).saturating_add(offset);
    sum.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}
