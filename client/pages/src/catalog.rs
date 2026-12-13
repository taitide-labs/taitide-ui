//! Static documentation catalog, navigation items, frameworks, and copy matching `content.ts`.

use nsh_base::theme;
use nsh_core::prelude::SharedString;
use taitide_shared::icons::BrandMark;

#[cfg(test)]
mod tests;

/// Resolves the monospace font family from `theme.json` with a system monospace fallback.
pub fn mono_font() -> SharedString {
    theme()
        .font_mono
        .clone()
        .unwrap_or_else(|| SharedString::from("monospace"))
}

/// Current minor release displayed in the header and footer.
pub const VERSION: &str = "3.4";

/// Header version badge label.
pub const VERSION_TAG: &str = "v3.4 Beta";

/// Compact GitHub star readout shown in the header.
pub const GITHUB_STARS: &str = "6.4K";

/// Upstream repository URL.
pub const REPO_URL: &str = "https://github.com/bilalgursen/liquid-glass";

/// Documentation site origin.
pub const SITE_ORIGIN: &str = "https://liquidglass.onemorethink.dev";

/// Plain-text index URL for AI agents.
pub const LLMS_TXT_URL: &str = "https://liquidglass.onemorethink.dev/llms.txt";

/// GitHub Sponsors URL.
pub const SPONSOR_URL: &str = "https://github.com/sponsors/bilalgursen";

/// OneMoreThink studio URL.
pub const ONEMORETHINK_URL: &str = "https://onemorethink.dev/";

/// Author GitHub profile URL.
pub const AUTHOR_GITHUB_URL: &str = "https://github.com/bilalgursen";

/// ThriveOnDev gold sponsor URL with UTM attribution.
pub const THRIVE_ON_DEV_URL: &str =
    "https://thriveondev.com?utm_source=liquidglass.onemorethink.dev";

/// Individual backer GitHub profile URL.
pub const BACKER_GITHUB_URL: &str = "https://github.com/f";

/// Individual backer GitHub avatar URL.
pub const BACKER_AVATAR_URL: &str = "https://avatars.githubusercontent.com/f?s=64";

/// Framework row metadata shown at the top of the docs sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameworkEntry {
    /// Framework display name.
    pub name: &'static str,
    /// Brand icon variant.
    pub mark: BrandMark,
    /// Whether this framework target is already available.
    pub ready: bool,
}

/// Ordered list of supported and upcoming frameworks.
pub const FRAMEWORKS: &[FrameworkEntry] = &[
    FrameworkEntry {
        name: "React",
        mark: BrandMark::React,
        ready: true,
    },
    FrameworkEntry {
        name: "Vue",
        mark: BrandMark::Vue,
        ready: false,
    },
    FrameworkEntry {
        name: "Svelte",
        mark: BrandMark::Svelte,
        ready: false,
    },
    FrameworkEntry {
        name: "Solid",
        mark: BrandMark::Solid,
        ready: false,
    },
    FrameworkEntry {
        name: "Angular",
        mark: BrandMark::Angular,
        ready: false,
    },
];

/// Navigation item for the "Get started" section and header `Docs` dropdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavDocEntry {
    /// URL slug.
    pub slug: &'static str,
    /// Human-readable page title.
    pub title: &'static str,
    /// Short description shown in the header `Docs` panel.
    pub description: &'static str,
    /// Whether this entry is the active `/docs` Introduction route.
    pub active: bool,
}

/// Ordered "Get started" documentation pages.
pub const GET_STARTED_PAGES: &[NavDocEntry] = &[
    NavDocEntry {
        slug: "introduction",
        title: "Introduction",
        description: "Glass components for React. Copy a file, get exactly what the demo shows.",
        active: true,
    },
    NavDocEntry {
        slug: "installation",
        title: "Installation",
        description: "Add components with the shadcn CLI, or copy the folder by hand.",
        active: false,
    },
    NavDocEntry {
        slug: "layout",
        title: "Building a screen",
        description: "The rules for a whole screen of glass: where it goes, one height per row, icons, gaps, and a list to check before you finish.",
        active: false,
    },
    NavDocEntry {
        slug: "ai",
        title: "For AI agents",
        description: "Machine-readable docs and a skill, so assistants install the real components instead of re-inventing them.",
        active: false,
    },
];

/// Sidebar release status badge kind for a component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogBadge {
    /// Newly introduced component in the featured minor release (`kind-new`).
    New,
    /// Improved or fixed component in the current release line (`kind-improved`).
    Updated,
}

/// Metadata for each of the 21 live components in `ComponentGrid` and the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComponentEntry {
    /// Route slug and demo key.
    pub slug: &'static str,
    /// Display title.
    pub title: &'static str,
    /// One-line signature shown at the bottom of the component tile.
    pub signature: &'static str,
    /// Optional release badge in the left sidebar.
    pub badge: Option<CatalogBadge>,
}

/// All 21 live components in exact `CATALOG` order (`carousel` is held back).
pub const CATALOG: &[ComponentEntry] = &[
    ComponentEntry {
        slug: "button",
        title: "Button",
        signature: "Swells under the pointer, bends the page behind it.",
        badge: Some(CatalogBadge::Updated),
    },
    ComponentEntry {
        slug: "action-button",
        title: "Action Button",
        signature: "The arrow is a droplet: press it and it melts in for good.",
        badge: None,
    },
    ComponentEntry {
        slug: "tabs",
        title: "Tabs",
        signature: "The selection travels as a lens that magnifies what it passes.",
        badge: Some(CatalogBadge::Updated),
    },
    ComponentEntry {
        slug: "badge",
        title: "Badge",
        signature: "Text flows through the glass; the rim bends each letter.",
        badge: None,
    },
    ComponentEntry {
        slug: "slide-to-confirm",
        title: "Slide to Confirm",
        signature: "Drag the glass thumb to the end to confirm.",
        badge: Some(CatalogBadge::Updated),
    },
    ComponentEntry {
        slug: "card",
        title: "Card",
        signature: "Holds your content; its rim bends what slides behind.",
        badge: None,
    },
    ComponentEntry {
        slug: "slider",
        title: "Slider",
        signature: "The thumb opens into a wide lens that bends the track and stretches as it moves.",
        badge: Some(CatalogBadge::Updated),
    },
    ComponentEntry {
        slug: "switch",
        title: "Switch",
        signature: "The knob swells into clear glass as it crosses, then settles white.",
        badge: None,
    },
    ComponentEntry {
        slug: "checkbox",
        title: "Checkbox",
        signature: "Always glass: the mark draws itself beneath a clear cap that swells when pressed.",
        badge: Some(CatalogBadge::Updated),
    },
    ComponentEntry {
        slug: "select",
        title: "Select",
        signature: "The list and its button are one liquid: a neck stretches between them, thins and snaps.",
        badge: None,
    },
    ComponentEntry {
        slug: "button-group",
        title: "Button Group",
        signature: "Several buttons, one body of glass.",
        badge: Some(CatalogBadge::Updated),
    },
    ComponentEntry {
        slug: "dropdown-menu",
        title: "Dropdown Menu",
        signature: "Actions pour out of the control that opens them, a whole button group included.",
        badge: None,
    },
    ComponentEntry {
        slug: "popover",
        title: "Popover",
        signature: "The button unfolds into a small surface, right where it is.",
        badge: None,
    },
    ComponentEntry {
        slug: "menu",
        title: "Menu",
        signature: "The button's glass grows into a full menu, on whichever side the menu lies.",
        badge: Some(CatalogBadge::Updated),
    },
    ComponentEntry {
        slug: "search",
        title: "Search",
        signature: "One field, several layers: they bud off as droplets when you wait, and answer together when you type.",
        badge: None,
    },
    ComponentEntry {
        slug: "input",
        title: "Input",
        signature: "A field whose clear button is a droplet of it: out while there is text, melted in when there is none.",
        badge: Some(CatalogBadge::Updated),
    },
    ComponentEntry {
        slug: "dialog",
        title: "Dialog",
        signature: "A pane of glass rises over the whole page, which dims and waits behind it.",
        badge: None,
    },
    ComponentEntry {
        slug: "accordion",
        title: "Accordion",
        signature: "A glass pill expands into a card while the others make room.",
        badge: None,
    },
    ComponentEntry {
        slug: "toast",
        title: "Toast",
        signature: "The page leans in towards one place, and a toast comes up out of it.",
        badge: None,
    },
    ComponentEntry {
        slug: "date-reel",
        title: "Date Reel",
        signature: "Flick a wheel of dates: it glides on and lands on an entry.",
        badge: Some(CatalogBadge::New),
    },
    ComponentEntry {
        slug: "sweep",
        title: "Sweep",
        signature: "A wave of colour crosses the screen, and the next page is there behind it.",
        badge: Some(CatalogBadge::Updated),
    },
];

/// Right-hand table of contents entry for the Introduction page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TocEntry {
    /// Section anchor identifier.
    pub id: &'static str,
    /// Section heading text.
    pub label: &'static str,
}

/// Ordered "On this page" sections for `/docs` Introduction.
pub const TOC_ITEMS: &[TocEntry] = &[
    TocEntry {
        id: "how-it-works",
        label: "How it works",
    },
    TocEntry {
        id: "browser-support",
        label: "Browser support",
    },
    TocEntry {
        id: "the-one-rule",
        label: "The one rule",
    },
];

/// Markdown representation of the Introduction page copied by `Copy page`.
pub const INTRODUCTION_MARKDOWN: &str = "\
# Introduction

Glass components for React. Copy a file, get exactly what the demo shows.

Liquid Glass UI is a set of React components drawn in WebGL2. Each does one thing the others don't. There is no npm package: you copy the files into your project, and they are yours.

## How it works

- **One engine.** One WebGL2 context draws every glass surface on the page, in plain TypeScript files with no graphics library; only Slider, Switch and Checkbox keep a renderer of their own, a second context in the same plain WebGL2. Where a component needs behaviour (keyboard, focus, forms, ARIA), it comes from UI SDK.
- **Your DOM.** The glass is a canvas behind your own elements, so any router, any styling and your own markup keep working.
- **Free at rest.** The render loop runs only while a spring moves and stops completely when nothing does.

## Browser support

The glass needs WebGL2, which current desktop and mobile browsers have. Without it, or before the first frame, every component keeps its plain CSS look: never a blank box. With reduced motion the springs stand still and the badge text stops.

## The one rule

Copy the files verbatim. The look lives in the exact shader constants and spring values. Customise through props and classes, never by editing the engine.
";
