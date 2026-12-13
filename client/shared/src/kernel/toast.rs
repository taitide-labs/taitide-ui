//! Pure DMMF state machine for `GlassToaster` with bounded stack capacity and zero `Instant` deps.

/// Maximum simultaneously tracked toast slots in [`ToastKernel`].
pub const MAX_TOAST_SLOTS: usize = 16;

/// Lifecycle phase of a single toast slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastSlotStatus {
    /// Just pushed, playing entrance spring.
    #[default]
    Starting,
    /// Fully visible and counting down its auto-dismiss timer when collapsed.
    Present,
    /// Dismissed or expired, playing exit animation before removal.
    Ending,
}

/// Metadata record tracked by [`ToastKernel`] for each mounted toast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToastSlot {
    /// Unique monotonically assigned toast identifier.
    pub id: u64,
    /// Current lifecycle phase.
    pub status: ToastSlotStatus,
    /// Remaining auto-dismiss timeout in milliseconds (`None` disables auto-dismiss).
    pub remaining_ms: Option<u64>,
    /// Elapsed milliseconds in the current transition phase (`Starting` or `Ending`).
    pub phase_elapsed_ms: u64,
}

/// Pure fixed-capacity DMMF kernel governing toast ordering, capacity, expansion, and timers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedToastKernel<const CAP: usize> {
    slots: [Option<ToastSlot>; CAP],
    len: usize,
    next_id: u64,
    expanded: bool,
    enter_duration_ms: u64,
    exit_duration_ms: u64,
    max_visible: usize,
}

/// Default production toast kernel with [`MAX_TOAST_SLOTS`] capacity.
pub type ToastKernel = BoundedToastKernel<MAX_TOAST_SLOTS>;

impl<const CAP: usize> BoundedToastKernel<CAP> {
    /// Creates an empty toast kernel with explicit enter/exit durations and visible stack cap.
    pub const fn new(enter_duration_ms: u64, exit_duration_ms: u64, max_visible: usize) -> Self {
        let cap = if max_visible == 0 {
            1
        } else if max_visible > CAP {
            CAP
        } else {
            max_visible
        };
        Self {
            slots: [None; CAP],
            len: 0,
            next_id: 1,
            expanded: false,
            enter_duration_ms,
            exit_duration_ms,
            max_visible: cap,
        }
    }

    /// Returns the number of mounted slots (including `Ending`).
    pub const fn total_mounted(&self) -> usize {
        self.len
    }

    /// Returns the number of active (non-`Ending`) slots.
    pub fn active_count(&self) -> usize {
        let mut count = 0;
        let mut idx = 0;
        while idx < self.len {
            if let Some(Some(slot)) = self.slots.get(idx)
                && slot.status != ToastSlotStatus::Ending
            {
                count += 1;
            }
            idx += 1;
        }
        count
    }

    /// Returns whether the stack is expanded into a full list (`false` whenever `active_count < 2`).
    pub const fn is_expanded(&self) -> bool {
        self.expanded
    }

    /// Returns the configured maximum number of simultaneously visible active toasts.
    pub const fn max_visible(&self) -> usize {
        self.max_visible
    }

    /// Pushes a new toast with optional auto-dismiss timeout and returns its unique `id`.
    pub fn push(&mut self, duration_ms: Option<u64>) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(1);
        if self.len >= CAP {
            self.remove_at(0);
        }
        let slot = ToastSlot {
            id,
            status: ToastSlotStatus::Starting,
            remaining_ms: duration_ms,
            phase_elapsed_ms: 0,
        };
        if let Some(target) = self.slots.get_mut(self.len) {
            *target = Some(slot);
            self.len += 1;
        }
        id
    }

    /// Transitions toast `id` to `Ending` immediately, collapsing if fewer than 2 remain active.
    pub fn dismiss(&mut self, id: u64) -> bool {
        let mut found = false;
        let mut idx = 0;
        while idx < self.len {
            if let Some(Some(slot)) = self.slots.get_mut(idx)
                && slot.id == id
                && slot.status != ToastSlotStatus::Ending
            {
                slot.status = ToastSlotStatus::Ending;
                slot.phase_elapsed_ms = 0;
                found = true;
                break;
            }
            idx += 1;
        }
        self.enforce_expanded_invariant();
        found
    }

    /// Dismisses the newest active toast if any exists.
    pub fn dismiss_newest(&mut self) -> Option<u64> {
        let mut idx = self.len;
        while idx > 0 {
            idx -= 1;
            if let Some(Some(slot)) = self.slots.get(idx)
                && slot.status != ToastSlotStatus::Ending
            {
                let id = slot.id;
                self.dismiss(id);
                return Some(id);
            }
        }
        None
    }

    /// Dismisses every active toast and collapses the expanded list.
    pub fn dismiss_all(&mut self) -> bool {
        let mut changed = false;
        let mut idx = 0;
        while idx < self.len {
            if let Some(Some(slot)) = self.slots.get_mut(idx)
                && slot.status != ToastSlotStatus::Ending
            {
                slot.status = ToastSlotStatus::Ending;
                slot.phase_elapsed_ms = 0;
                changed = true;
            }
            idx += 1;
        }
        self.expanded = false;
        changed
    }

    /// Sets expanded state while enforcing the invariant `expanded => active_count >= 2`.
    pub fn set_expanded(&mut self, expanded: bool) {
        if expanded && self.active_count() < 2 {
            self.expanded = false;
            return;
        }
        self.expanded = expanded;
    }

    /// Toggles expanded state while enforcing `expanded => active_count >= 2`.
    pub fn toggle_expanded(&mut self) {
        let next = !self.expanded;
        self.set_expanded(next);
    }

    /// Advances all toast timers by `dt_ms` milliseconds (pausing countdown while expanded).
    pub fn advance(&mut self, dt_ms: u64) -> bool {
        if self.len == 0 {
            return false;
        }
        let mut changed = false;
        let paused = self.expanded;
        let mut idx = 0;
        while idx < self.len {
            let mut remove = false;
            if let Some(Some(slot)) = self.slots.get_mut(idx) {
                match slot.status {
                    ToastSlotStatus::Starting => {
                        slot.phase_elapsed_ms = slot.phase_elapsed_ms.saturating_add(dt_ms);
                        if slot.phase_elapsed_ms >= self.enter_duration_ms {
                            slot.status = ToastSlotStatus::Present;
                            slot.phase_elapsed_ms = 0;
                            changed = true;
                        }
                    }
                    ToastSlotStatus::Present => {
                        if !paused && let Some(rem) = slot.remaining_ms {
                            let next_rem = rem.saturating_sub(dt_ms);
                            slot.remaining_ms = Some(next_rem);
                            if next_rem == 0 {
                                slot.status = ToastSlotStatus::Ending;
                                slot.phase_elapsed_ms = 0;
                                changed = true;
                            }
                        }
                    }
                    ToastSlotStatus::Ending => {
                        slot.phase_elapsed_ms = slot.phase_elapsed_ms.saturating_add(dt_ms);
                        if slot.phase_elapsed_ms >= self.exit_duration_ms {
                            remove = true;
                            changed = true;
                        }
                    }
                }
            }
            if remove {
                self.remove_at(idx);
            } else {
                idx += 1;
            }
        }
        if changed {
            self.enforce_expanded_invariant();
        }
        changed
    }

    /// Returns visible active count capped to `max_visible`.
    pub fn visible_active_count(&self) -> usize {
        self.active_count().min(self.max_visible)
    }

    /// Collects visible slots (newest `limit` active + any `Ending`), oldest first.
    pub fn visible_slots(&self, limit: usize) -> Vec<ToastSlot> {
        let cap = limit.max(1);
        let skip = self.active_count().saturating_sub(cap);
        let mut seen_active = 0usize;
        let mut out = Vec::new();
        let mut idx = 0;
        while idx < self.len {
            if let Some(Some(slot)) = self.slots.get(idx) {
                if slot.status == ToastSlotStatus::Ending {
                    out.push(*slot);
                } else {
                    if seen_active >= skip {
                        out.push(*slot);
                    }
                    seen_active += 1;
                }
            }
            idx += 1;
        }
        out
    }

    /// Checks whether every mounted slot has a strictly unique `id`.
    pub fn has_unique_ids(&self) -> bool {
        let mut i = 0;
        while i < self.len {
            let mut j = i + 1;
            while j < self.len {
                if let (Some(Some(a)), Some(Some(b))) = (self.slots.get(i), self.slots.get(j))
                    && a.id == b.id
                {
                    return false;
                }
                j += 1;
            }
            i += 1;
        }
        true
    }

    fn enforce_expanded_invariant(&mut self) {
        if self.active_count() < 2 {
            self.expanded = false;
        }
    }

    fn remove_at(&mut self, index: usize) {
        if index >= self.len {
            return;
        }
        let mut i = index;
        while i + 1 < self.len {
            let next_val = self.slots.get(i + 1).copied().flatten();
            if let Some(dst) = self.slots.get_mut(i) {
                *dst = next_val;
            }
            i += 1;
        }
        self.len -= 1;
        if let Some(tail) = self.slots.get_mut(self.len) {
            *tail = None;
        }
    }
}

/// Returns whether a toast card at stack `rank` (`0` = newest/frontmost) should expose interactive controls.
pub const fn toast_card_is_interactive(rank: usize, expanded: bool) -> bool {
    expanded || rank == 0
}
