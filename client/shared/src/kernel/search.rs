//! Pure DMMF state machine and monotonic generation guard for `GlassSearch`.

/// Maximum number of layer droplets that can bud off the search pill.
pub const MAX_SEARCH_DROPLETS: usize = 4;
/// Minimum body width in points reserved for the search icon and input while droplets are out.
pub const SEARCH_BODY_MIN_PT: f32 = 100.0;
/// Diameter of each budding circular layer droplet in points.
pub const SEARCH_DROPLET_SIZE_PT: f32 = 36.0;
/// Gap between adjacent budding droplets in points.
pub const SEARCH_DROPLET_GAP_PT: f32 = 6.0;

/// Explicit lifecycle phase of [`SearchKernel`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SearchPhase {
    /// Resting collapsed pill, not focused and no open results.
    #[default]
    Idle,
    /// Focused or hovered with empty query and rested layer droplets visible.
    FocusedDroplets,
    /// Results panel open for a non-empty query or chosen layer filter.
    Open,
    /// Explicitly dismissed by outside click or Escape until focused or edited again.
    Dismissed,
}

/// Complete pure state managed by [`SearchKernel`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchState {
    /// Current UI phase.
    pub phase: SearchPhase,
    /// Current query text.
    pub query: String,
    /// Active single-layer filter key, if narrowed.
    pub chosen_layer: Option<String>,
    /// Monotonic generation token invalidating all older async layer responses.
    pub query_gen: u64,
    /// Number of in-flight async layer providers for `query_gen`.
    pub pending_async: usize,
    /// Whether the search input currently holds focus.
    pub focused: bool,
    /// Whether the pointer currently hovers the search host.
    pub hovered: bool,
    /// Whether the hover/focus rest delay for layer droplets has elapsed.
    pub rested: bool,
}

impl SearchState {
    /// Creates a new search state with an optional initial layer filter.
    pub fn new(default_layer: Option<String>) -> Self {
        let phase = if default_layer.is_some() {
            SearchPhase::Open
        } else {
            SearchPhase::Idle
        };
        Self {
            phase,
            chosen_layer: default_layer,
            ..Self::default()
        }
    }

    /// Returns `true` when either a query or a layer filter is active and not dismissed.
    pub fn is_active(&self) -> bool {
        self.phase != SearchPhase::Dismissed
            && (!self.query.is_empty() || self.chosen_layer.is_some())
    }

    /// Returns `true` when the results dropdown panel should be shown.
    pub fn is_panel_open(&self, has_rows: bool) -> bool {
        self.is_active() && (has_rows || self.pending_async == 0)
    }

    /// Returns `true` when layer droplets should bud off the right edge.
    pub fn droplets_apart(&self, fit_count: usize) -> bool {
        (self.focused || self.hovered)
            && !self.is_active()
            && self.rested
            && fit_count > 0
            && self.query.is_empty()
            && self.chosen_layer.is_none()
    }
}

/// Pure events accepted by [`SearchKernel::transition`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchEvent {
    /// Input gained focus.
    Focus,
    /// Input lost focus.
    Blur,
    /// Pointer hover state changed.
    Hover(bool),
    /// Layer droplet rest delay elapsed.
    RestElapsed,
    /// User typed or replaced the query string.
    QueryChanged(String),
    /// User cleared the query string completely.
    ClearQuery,
    /// User picked or cleared a single layer filter.
    SelectLayer(Option<String>),
    /// User pressed `Escape`.
    Escape,
    /// User clicked outside the search control and dropdown.
    DismissOutside,
    /// User activated a result row.
    ActivateItem,
    /// Imperative shell dispatched `count` async layer requests for the current `query_gen`.
    AsyncStarted {
        /// Number of async providers started.
        count: usize,
    },
    /// An async layer provider attempted to deliver results for `generation`.
    AsyncResolved {
        /// Generation token captured when the request was started.
        generation: u64,
    },
}

/// Pure outcome of applying a [`SearchEvent`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchOutcome {
    /// Whether an `AsyncResolved` payload matched the live `query_gen` and must be accepted.
    pub accept_async: bool,
    /// Whether existing remote results must be purged immediately.
    pub clear_remote: bool,
    /// Whether async providers should be re-dispatched for the updated `query_gen`.
    pub trigger_async: bool,
}

/// Pure DMMF state machine for `GlassSearch`.
pub struct SearchKernel;

impl SearchKernel {
    /// Applies `event` to `state`, enforcing monotonic `query_gen` and stale-response rejection.
    pub fn transition(state: &mut SearchState, event: SearchEvent) -> SearchOutcome {
        let mut outcome = SearchOutcome {
            accept_async: false,
            clear_remote: false,
            trigger_async: false,
        };
        match event {
            SearchEvent::Focus => {
                state.focused = true;
                if state.phase == SearchPhase::Dismissed
                    && (!state.query.is_empty() || state.chosen_layer.is_some())
                {
                    state.phase = SearchPhase::Open;
                } else {
                    Self::recompute_phase(state);
                }
            }
            SearchEvent::Blur => {
                state.focused = false;
                if !state.hovered {
                    state.rested = false;
                }
                Self::recompute_phase(state);
            }
            SearchEvent::Hover(is_hovered) => {
                state.hovered = is_hovered;
                if !state.focused && !state.hovered {
                    state.rested = false;
                }
                Self::recompute_phase(state);
            }
            SearchEvent::RestElapsed => {
                if (state.focused || state.hovered)
                    && state.query.is_empty()
                    && state.chosen_layer.is_none()
                {
                    state.rested = true;
                    state.phase = SearchPhase::FocusedDroplets;
                }
            }
            SearchEvent::QueryChanged(next) => return Self::apply_query_changed(state, next),
            SearchEvent::ClearQuery => return Self::apply_clear_query(state),
            SearchEvent::SelectLayer(layer) => return Self::apply_select_layer(state, layer),
            SearchEvent::Escape => return Self::apply_escape(state),
            SearchEvent::DismissOutside => {
                state.focused = false;
                state.rested = false;
                state.query_gen = state.query_gen.wrapping_add(1);
                state.pending_async = 0;
                state.phase = SearchPhase::Dismissed;
                outcome.clear_remote = true;
            }
            SearchEvent::ActivateItem => {
                state.query.clear();
                state.chosen_layer = None;
                state.rested = false;
                state.query_gen = state.query_gen.wrapping_add(1);
                state.pending_async = 0;
                state.phase = SearchPhase::Idle;
                outcome.clear_remote = true;
            }
            SearchEvent::AsyncStarted { count } => {
                state.pending_async = count;
            }
            SearchEvent::AsyncResolved { generation } => {
                if generation == state.query_gen && state.is_active() {
                    state.pending_async = state.pending_async.saturating_sub(1);
                    outcome.accept_async = true;
                }
            }
        }
        outcome
    }

    fn apply_query_changed(state: &mut SearchState, next: String) -> SearchOutcome {
        if next.is_empty() {
            return Self::apply_clear_query(state);
        }
        state.query = next;
        state.rested = false;
        state.query_gen = state.query_gen.wrapping_add(1);
        state.pending_async = 0;
        state.phase = SearchPhase::Open;
        SearchOutcome {
            accept_async: false,
            clear_remote: true,
            trigger_async: true,
        }
    }

    fn apply_clear_query(state: &mut SearchState) -> SearchOutcome {
        state.query.clear();
        state.query_gen = state.query_gen.wrapping_add(1);
        state.pending_async = 0;
        let trigger_async = if state.chosen_layer.is_some() {
            state.phase = SearchPhase::Open;
            true
        } else {
            state.phase = if state.rested && (state.focused || state.hovered) {
                SearchPhase::FocusedDroplets
            } else {
                SearchPhase::Idle
            };
            false
        };
        SearchOutcome {
            accept_async: false,
            clear_remote: true,
            trigger_async,
        }
    }

    fn apply_select_layer(state: &mut SearchState, layer: Option<String>) -> SearchOutcome {
        state.chosen_layer = layer;
        state.rested = false;
        state.query_gen = state.query_gen.wrapping_add(1);
        state.pending_async = 0;
        let trigger_async = if !state.query.is_empty() || state.chosen_layer.is_some() {
            state.phase = SearchPhase::Open;
            true
        } else {
            state.phase = SearchPhase::Idle;
            false
        };
        SearchOutcome {
            accept_async: false,
            clear_remote: true,
            trigger_async,
        }
    }

    fn apply_escape(state: &mut SearchState) -> SearchOutcome {
        state.query_gen = state.query_gen.wrapping_add(1);
        state.pending_async = 0;
        let mut trigger_async = false;
        if !state.query.is_empty() {
            state.query.clear();
            if state.chosen_layer.is_some() {
                state.phase = SearchPhase::Open;
                trigger_async = true;
            } else {
                state.phase = SearchPhase::Idle;
            }
        } else if state.chosen_layer.is_some() {
            state.chosen_layer = None;
            state.phase = SearchPhase::Idle;
        } else {
            state.rested = false;
            state.phase = SearchPhase::Dismissed;
        }
        SearchOutcome {
            accept_async: false,
            clear_remote: true,
            trigger_async,
        }
    }

    fn recompute_phase(state: &mut SearchState) {
        if state.phase == SearchPhase::Dismissed {
            return;
        }
        if !state.query.is_empty() || state.chosen_layer.is_some() {
            state.phase = SearchPhase::Open;
        } else if (state.focused || state.hovered) && state.rested {
            state.phase = SearchPhase::FocusedDroplets;
        } else {
            state.phase = SearchPhase::Idle;
        }
    }
}

/// Computes how many layer droplets (`0` or `2..=MAX_SEARCH_DROPLETS`) fit cleanly inside `host_w`.
pub fn droplet_fit_count(host_w: f32, total_layers: usize) -> usize {
    if total_layers <= 1 || !host_w.is_finite() {
        return 0;
    }
    let pitch = SEARCH_DROPLET_SIZE_PT + SEARCH_DROPLET_GAP_PT;
    let available = host_w - SEARCH_BODY_MIN_PT;
    if available <= 0.0 {
        return 0;
    }
    let max_fit = (available / pitch).floor() as usize;
    let fit = max_fit.min(MAX_SEARCH_DROPLETS).min(total_layers);
    if fit < 2 { 0 } else { fit }
}
