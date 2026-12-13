//! Search item/layer data types, ranking, and async responder for [`super::GlassSearch`].

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::icons::IconName;

/// A single result entry inside a [`GlassSearchLayer`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlassSearchItem {
    /// Stable identifier within its layer.
    pub value: SharedString,
    /// Primary display label matched against the search query.
    pub label: SharedString,
    /// Optional secondary subtitle shown below `label`.
    pub description: Option<SharedString>,
    /// Optional item icon overriding its parent layer's icon.
    pub icon: Option<IconName>,
    /// Additional searchable keywords.
    pub keywords: Vec<SharedString>,
    /// Disables selection for this item.
    pub disabled: bool,
}

impl GlassSearchItem {
    /// Creates an enabled search item with `value` and `label`.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            icon: None,
            keywords: Vec::new(),
            disabled: false,
        }
    }

    /// Sets the optional secondary description line.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets an explicit icon for this item.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Appends searchable keywords for this item.
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }

    /// Marks this item disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Callback handle passed to an async layer search function to deliver delayed results.
pub(super) type ResolveCallback = Rc<dyn Fn(&str, Vec<GlassSearchItem>)>;

/// Continuation handle passed to [`GlassSearchLayer::with_async_search`] handlers.
#[derive(Clone)]
pub struct SearchResponder {
    generation: u64,
    current_gen: Stored<u64>,
    layer_value: SharedString,
    deliver: ResolveCallback,
    finish: Rc<dyn Fn()>,
}

impl SearchResponder {
    pub(super) fn new(
        generation: u64,
        current_gen: Stored<u64>,
        layer_value: SharedString,
        deliver: ResolveCallback,
        finish: Rc<dyn Fn()>,
    ) -> Self {
        Self {
            generation,
            current_gen,
            layer_value,
            deliver,
            finish,
        }
    }

    /// Returns `true` if this search request has been superseded by a newer query or layer change.
    pub fn is_cancelled(&self) -> bool {
        self.current_gen.get() != self.generation
    }

    /// Delivers async search results if the request is still active.
    pub fn resolve(self, items: Vec<GlassSearchItem>) {
        if self.is_cancelled() {
            return;
        }
        (self.deliver)(&self.layer_value, items);
        (self.finish)();
    }
}

/// Async search function invoked when query or active layer changes.
pub type SearchAsyncFn = Rc<dyn Fn(String, SearchResponder)>;

/// A searchable category layer (e.g. `Apps`, `Files`, `People`, `Actions`).
#[derive(Clone)]
pub struct GlassSearchLayer {
    /// Unique identifier for this layer.
    pub value: SharedString,
    /// Display name used on chips, layer badges, and accessibility labels.
    pub label: SharedString,
    /// Icon displayed on the layer's budding droplet, chip, and fallback rows.
    pub icon: IconName,
    /// Synchronous items known upfront.
    pub items: Vec<GlassSearchItem>,
    /// Optional async provider resolving delayed items via `set_timeout` or network.
    pub search: Option<SearchAsyncFn>,
}

impl PartialEq for GlassSearchLayer {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
            && self.label == other.label
            && self.icon == other.icon
            && self.items == other.items
            && self.search.is_some() == other.search.is_some()
    }
}

impl GlassSearchLayer {
    /// Creates a synchronous search layer with upfront `items`.
    pub fn new(
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: IconName,
        items: Vec<GlassSearchItem>,
    ) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon,
            items,
            search: None,
        }
    }

    /// Attaches an async search provider to this layer.
    pub fn with_async_search(mut self, search: impl Fn(String, SearchResponder) + 'static) -> Self {
        self.search = Some(Rc::new(search));
        self
    }
}

/// Payload emitted when a search result is activated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlassSearchAction {
    /// Activated item's `value`.
    pub item_value: SharedString,
    /// Activated item's `label`.
    pub item_label: SharedString,
    /// Owning layer's `value`.
    pub layer_value: SharedString,
    /// Owning layer's `label`.
    pub layer_label: SharedString,
}

#[derive(Clone, PartialEq)]
pub(super) struct RankedRow {
    pub key: SharedString,
    pub item: GlassSearchItem,
    pub layer: GlassSearchLayer,
    pub score: u8,
}

pub(super) fn fold_ascii(text: &str) -> String {
    text.trim().to_lowercase()
}

fn rank_item(item: &GlassSearchItem, typed: &str) -> u8 {
    if typed.is_empty() {
        return 1;
    }
    let label = fold_ascii(&item.label);
    if label.starts_with(typed) {
        return 5;
    }
    if label
        .split([' ', '-', '_', '.', '/'])
        .any(|word| word.starts_with(typed))
    {
        return 4;
    }
    if label.contains(typed) {
        return 3;
    }
    if item
        .keywords
        .iter()
        .any(|kw| fold_ascii(kw).contains(typed))
    {
        return 2;
    }
    0
}

pub(super) fn compute_ranked_rows(
    layers: &[GlassSearchLayer],
    chosen_layer: Option<&str>,
    query: &str,
    remote: &[(SharedString, Vec<GlassSearchItem>)],
    limit: usize,
) -> (Vec<RankedRow>, Vec<GlassSearchLayer>) {
    let typed = fold_ascii(query);
    let mut found = Vec::new();
    let mut seen = Vec::<String>::new();

    for layer in layers {
        if let Some(chosen) = chosen_layer
            && layer.value.as_ref() != chosen
        {
            continue;
        }
        for item in &layer.items {
            let score = rank_item(item, &typed);
            push_if_matched(layer, item, score, &mut seen, &mut found);
        }
        if let Some((_, items)) = remote.iter().find(|(k, _)| *k == layer.value) {
            for item in items {
                let score = rank_item(item, &typed).max(1);
                push_if_matched(layer, item, score, &mut seen, &mut found);
            }
        }
    }

    found.sort_by_key(|a| std::cmp::Reverse(a.score));
    let mut answered = Vec::new();
    for layer in layers {
        if found.iter().any(|r| r.layer.value == layer.value) {
            answered.push(layer.clone());
        }
    }
    found.truncate(limit.max(1));
    (found, answered)
}

fn push_if_matched(
    layer: &GlassSearchLayer,
    item: &GlassSearchItem,
    score: u8,
    seen: &mut Vec<String>,
    out: &mut Vec<RankedRow>,
) {
    if score == 0 {
        return;
    }
    let key = format!("{}:{}", layer.value, item.value);
    if seen.iter().any(|existing| existing == &key) {
        return;
    }
    seen.push(key.clone());
    out.push(RankedRow {
        key: SharedString::from(key),
        item: item.clone(),
        layer: layer.clone(),
        score,
    });
}

pub(super) fn completion_for(
    top: Option<&RankedRow>,
    query: &str,
) -> Option<(String, SharedString)> {
    let row = top?;
    if query.is_empty() || query.len() >= 32 {
        return None;
    }
    let q_chars = query.chars().count();
    let label_chars = row.item.label.chars().count();
    if label_chars <= q_chars {
        return None;
    }
    let prefix: String = row.item.label.chars().take(q_chars).collect();
    if fold_ascii(&prefix) != fold_ascii(query) {
        return None;
    }
    let rest: String = row.item.label.chars().skip(q_chars).collect();
    Some((rest, row.layer.label.clone()))
}
