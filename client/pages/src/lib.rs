//! Liquid Glass documentation shell and interactive showcase pages.

use nsh_base::theme;
use nsh_core::prelude::*;

/// Root documentation screen placeholder before the full 1:1 `/docs` page lands.
#[component]
pub fn DocsIntroductionPage() -> impl IntoElement {
    view()
        .flex_1()
        .bg(move || theme().background)
        .text_color(move || theme().foreground)
        .items_center()
        .justify_center()
        .child(text("Liquid Glass UI"))
}
