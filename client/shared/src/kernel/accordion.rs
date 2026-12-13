//! Pure DMMF state machine for `GlassAccordion`.

/// Configuration rules governing accordion expansion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccordionRules {
    /// Allows multiple items to stay open simultaneously.
    pub multiple: bool,
    /// Allows closing the last expanded item.
    pub collapsible: bool,
    /// Blocks all user mutations when `true`.
    pub disabled: bool,
}

impl Default for AccordionRules {
    fn default() -> Self {
        Self {
            multiple: false,
            collapsible: true,
            disabled: false,
        }
    }
}

/// Pure event accepted by [`AccordionKernel::transition`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccordionEvent {
    /// User toggled a specific item key (header/pill press).
    Toggle(String),
    /// User pressed `Escape` or the close (`×`) control.
    CollapseAll,
    /// User stepped relative to the currently open item (`-1` previous, `+1` next).
    Step {
        /// Ordered `(key, disabled)` descriptors of every item in the accordion.
        items: Vec<(String, bool)>,
        /// Direction (`-1` or `+1`).
        delta: isize,
    },
}

/// Pure transition result for [`AccordionKernel`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccordionTransition {
    /// Resulting open item keys.
    pub open: Vec<String>,
    /// Whether the open set changed and should notify listeners/animate layout.
    pub changed: bool,
}

/// Pure DMMF state machine for `GlassAccordion`.
pub struct AccordionKernel;

impl AccordionKernel {
    /// Computes the next open item list for `event` under `rules`.
    pub fn transition(
        current: &[String],
        event: AccordionEvent,
        rules: AccordionRules,
    ) -> AccordionTransition {
        if rules.disabled {
            return AccordionTransition {
                open: current.to_vec(),
                changed: false,
            };
        }
        let next = match event {
            AccordionEvent::Toggle(target) => {
                toggle_open_keys(current, &target, rules.multiple, rules.collapsible)
            }
            AccordionEvent::CollapseAll => {
                if !rules.collapsible {
                    current.to_vec()
                } else {
                    Vec::new()
                }
            }
            AccordionEvent::Step { items, delta } => {
                match find_neighbor_key(&items, current, delta) {
                    Some(target) => vec![target],
                    None => current.to_vec(),
                }
            }
        };
        let changed = next != current;
        AccordionTransition {
            open: next,
            changed,
        }
    }
}

/// Pure toggle helper operating on `String` keys.
pub fn toggle_open_keys(
    current: &[String],
    target: &str,
    multiple: bool,
    collapsible: bool,
) -> Vec<String> {
    let is_open = current.iter().any(|item| item == target);
    let next: Vec<String> = if is_open {
        current
            .iter()
            .filter(|item| item.as_str() != target)
            .cloned()
            .collect()
    } else if multiple {
        let mut list = current.to_vec();
        list.push(target.to_owned());
        list
    } else {
        vec![target.to_owned()]
    };
    if !collapsible && next.is_empty() {
        return current.to_vec();
    }
    next
}

/// Finds the next enabled sibling key in `delta` direction (`-1` or `+1`) from the first open key.
pub fn find_neighbor_key(
    items: &[(String, bool)],
    open: &[String],
    delta: isize,
) -> Option<String> {
    let cur = open.first()?;
    let idx = items.iter().position(|(key, _)| key == cur)? as isize;
    let mut probe = idx.checked_add(delta)?;
    while probe >= 0 && (probe as usize) < items.len() {
        if let Some((key, disabled)) = items.get(probe as usize)
            && !disabled
        {
            return Some(key.clone());
        }
        probe = probe.checked_add(delta)?;
    }
    None
}

/// Bounded fixed-capacity bitmask model (`N <= 16`) mirroring `toggle_open_keys` for exhaustive Kani verification.
pub fn toggle_open_mask(mask: u16, target: u8, multiple: bool, collapsible: bool) -> u16 {
    if target >= 16 {
        return mask;
    }
    let bit = 1_u16 << target;
    let is_open = (mask & bit) != 0;
    let next = if is_open {
        mask & !bit
    } else if multiple {
        mask | bit
    } else {
        bit
    };
    if !collapsible && next == 0 {
        mask
    } else {
        next
    }
}
