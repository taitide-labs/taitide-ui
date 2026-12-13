//! Native Shell application root for Taitide UI.

use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;
use taitide_pages::docs_introduction_page;
use taitide_shared::sweep::sweep_root;

#[cfg(test)]
mod tests;

/// Native module registration for `nsh run` and `nsh package`.
#[native_module("taitide-ui/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

/// Application root window hosting the Liquid Glass showcase inside `sweep_root`.
#[component]
pub fn App() -> impl IntoElement {
    app_window()
        .id("main")
        .content(|| sweep_root(docs_introduction_page))
}
