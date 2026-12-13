use std::collections::HashMap;
use std::time::{Duration, UNIX_EPOCH};

use nsh_app_taitide_ui::App;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::{point, px};
use nsh_core::time::Clock;
use nsh_core::{NodeId, ViewKind};
use nsh_engine::{Bounds, ColorScheme, EngineConfig, Environment, Points, Root, Size};
use nsh_testing::{DragOptions, Headless, LayoutNode};

#[derive(Clone, Copy)]
struct RectInfo {
    bounds: Bounds<Points>,
    hidden: bool,
    clipped: bool,
}

const FIXED_EPOCH_SECS: u64 = 1_797_000_000;
const DESKTOP_W: f32 = 1440.0;
const DESKTOP_H: f32 = 900.0;
const COMPACT_W: f32 = 430.0;
const COMPACT_H: f32 = 932.0;

fn start_app(
    width: f32,
    height: f32,
    idiom: Idiom,
    scheme: ColorScheme,
) -> Result<Headless, String> {
    let cfg = EngineConfig {
        viewport: Size::new(Points(width), Points(height)),
        environment: Environment {
            os: Os::MacOs,
            idiom,
            color_scheme: scheme,
            ..Environment::default()
        },
        clock: Clock::manual(UNIX_EPOCH + Duration::from_secs(FIXED_EPOCH_SECS)),
        ..EngineConfig::new(Root::of::<App>())
    };
    Headless::start(cfg).map_err(|err| err.to_string())
}

fn desktop_light() -> Result<Headless, String> {
    start_app(DESKTOP_W, DESKTOP_H, Idiom::Desktop, ColorScheme::Light)
}

fn desktop_dark() -> Result<Headless, String> {
    start_app(DESKTOP_W, DESKTOP_H, Idiom::Desktop, ColorScheme::Dark)
}

fn compact_mobile() -> Result<Headless, String> {
    start_app(COMPACT_W, COMPACT_H, Idiom::Phone, ColorScheme::Light)
}

fn ensure(cond: bool, msg: impl Into<String>) -> Result<(), String> {
    if cond { Ok(()) } else { Err(msg.into()) }
}

fn fmt_bounds(b: Bounds<Points>) -> String {
    format!(
        "[x={:.1}..{:.1} (w={:.1}), y={:.1}..{:.1} (h={:.1})]",
        b.left().0,
        b.right().0,
        b.size.width.0,
        b.top().0,
        b.bottom().0,
        b.size.height.0
    )
}

fn fmt_layout(label: &str, vl: RectInfo) -> String {
    format!(
        "{label}: {} hidden={} clipped={}",
        fmt_bounds(vl.bounds),
        vl.hidden,
        vl.clipped
    )
}

fn require_layout(app: &Headless, selector: &str) -> Result<RectInfo, String> {
    let vl = app
        .screen()
        .layout(selector)?
        .ok_or_else(|| format!("selector `{selector}` did not resolve to any laid-out view"))?;
    Ok(RectInfo {
        bounds: vl.bounds,
        hidden: vl.hidden,
        clipped: vl.clipped,
    })
}

fn find_primary_vertical_scroll(nodes: &[LayoutNode]) -> Option<NodeId> {
    nodes
        .iter()
        .filter(|n| {
            !n.hidden
                && n.kind == ViewKind::Scroll
                && n.scroll.as_ref().is_some_and(|s| !s.horizontal)
        })
        .max_by(|a, b| {
            let ah = a
                .scroll
                .as_ref()
                .and_then(|s| s.content_size)
                .map_or(a.bounds.size.height.0, |sz| sz.height.0);
            let bh = b
                .scroll
                .as_ref()
                .and_then(|s| s.content_size)
                .map_or(b.bounds.size.height.0, |sz| sz.height.0);
            ah.total_cmp(&bh)
        })
        .map(|n| n.id)
}

fn scroll_selector_into_view(
    app: &mut Headless,
    selector: &str,
    viewport_h: f32,
) -> Result<RectInfo, String> {
    let initial = require_layout(app, selector)?;
    let center_y = (initial.bounds.top().0 + initial.bounds.bottom().0) * 0.5;
    let desired_y = viewport_h * 0.45;
    let delta = center_y - desired_y;
    if delta.abs() >= 10.0 {
        let nodes = app.screen().layout_nodes();
        if let Some(scroll_id) = find_primary_vertical_scroll(&nodes) {
            let scroll_sel = format!("view:{scroll_id}");
            if let Err(err) = app.scroll(&scroll_sel, px(delta))
                && !err.contains("cannot scroll by")
            {
                return Err(err);
            }
        }
    }
    require_layout(app, selector)
}

fn assert_tree_sanity(app: &Headless, label: &str) -> Result<(), String> {
    let nodes = app.screen().layout_nodes();
    ensure(
        !nodes.is_empty(),
        format!("{label}: layout_nodes() returned empty tree"),
    )?;
    for node in &nodes {
        if node.hidden {
            continue;
        }
        let b = node.bounds;
        let finite = b.origin.x.0.is_finite()
            && b.origin.y.0.is_finite()
            && b.size.width.0.is_finite()
            && b.size.height.0.is_finite();
        ensure(
            finite && b.size.width.0 >= 0.0 && b.size.height.0 >= 0.0,
            format!(
                "{label}: non-finite or negative node id={} kind={:?} test_id={:?} bounds={}",
                node.id,
                node.kind,
                node.test_id,
                fmt_bounds(b)
            ),
        )?;
        if node.kind == ViewKind::Input {
            ensure(
                b.size.width.0 > 0.0 && b.size.height.0 > 0.0,
                format!(
                    "{label}: zero-sized input node id={} test_id={:?} bounds={}",
                    node.id,
                    node.test_id,
                    fmt_bounds(b)
                ),
            )?;
        }
    }

    let interactive_roles = [
        "role:button",
        "role:tab",
        "role:switch",
        "role:checkbox",
        "role:adjustable",
    ];
    for role in interactive_roles {
        let count = app.screen().count(role)?;
        for idx in 0..count {
            let sel = format!("{role} >> nth={idx}");
            if let Some(vl) = app.screen().layout(&sel)? {
                let info = RectInfo {
                    bounds: vl.bounds,
                    hidden: vl.hidden,
                    clipped: vl.clipped,
                };
                if !info.hidden {
                    ensure(
                        info.bounds.size.width.0 > 0.0 && info.bounds.size.height.0 > 0.0,
                        format!(
                            "{label}: zero-sized interactive control `{sel}` -> {}",
                            fmt_layout(&sel, info)
                        ),
                    )?;
                }
            }
        }
    }
    Ok(())
}

fn assert_bounds_within_viewport(
    label: &str,
    b: Bounds<Points>,
    vw: f32,
    vh: f32,
) -> Result<(), String> {
    ensure(
        b.left().0 >= -1.0
            && b.top().0 >= -1.0
            && b.right().0 <= vw + 1.0
            && b.bottom().0 <= vh + 1.0,
        format!(
            "{label} overflows viewport ({vw:.0}x{vh:.0}): {}",
            fmt_bounds(b)
        ),
    )
}

fn assert_within_viewport(label: &str, vl: RectInfo, vw: f32, vh: f32) -> Result<(), String> {
    assert_bounds_within_viewport(label, vl.bounds, vw, vh)
}

fn assert_visible_row(label: &str, vl: RectInfo, vw: f32, vh: f32) -> Result<(), String> {
    ensure(
        !vl.hidden,
        format!("{label} is hidden: {}", fmt_layout(label, vl)),
    )?;
    ensure(
        !vl.clipped,
        format!("{label} is clipped: {}", fmt_layout(label, vl)),
    )?;
    ensure(
        vl.bounds.size.width.0 > 0.0 && vl.bounds.size.height.0 >= 16.0,
        format!(
            "{label} has collapsed size (expected w>0, h>=16): {}",
            fmt_layout(label, vl)
        ),
    )?;
    assert_within_viewport(label, vl, vw, vh)
}

fn assert_vertical_non_overlap(context: &str, rows: &[(&str, RectInfo)]) -> Result<(), String> {
    let mut sorted: Vec<(&str, RectInfo)> = rows.to_vec();
    sorted.sort_by(|a, b| a.1.bounds.top().0.total_cmp(&b.1.bounds.top().0));
    for pair in sorted.windows(2) {
        let Some((prev_name, prev_vl)) = pair.first() else {
            continue;
        };
        let Some((next_name, next_vl)) = pair.get(1) else {
            continue;
        };
        ensure(
            prev_vl.bounds.bottom().0 <= next_vl.bounds.top().0 + 0.5,
            format!(
                "{context}: vertical overlap between `{prev_name}` ({}) and `{next_name}` ({})",
                fmt_bounds(prev_vl.bounds),
                fmt_bounds(next_vl.bounds)
            ),
        )?;
    }
    Ok(())
}

fn find_text_layout(
    app: &Headless,
    text_exact: &str,
    near_y: Option<f32>,
) -> Result<RectInfo, String> {
    let nodes = app.screen().layout_nodes();
    let by_id: HashMap<NodeId, &LayoutNode> = nodes.iter().map(|n| (n.id, n)).collect();
    let mut matches: Vec<&LayoutNode> = nodes
        .iter()
        .filter(|n| !n.hidden && n.text.as_ref().is_some_and(|t| t.text.text == text_exact))
        .collect();
    if let Some(target_y) = near_y {
        matches.sort_by(|a, b| {
            let da = (a.bounds.top().0 - target_y).abs();
            let db = (b.bounds.top().0 - target_y).abs();
            da.total_cmp(&db)
        });
    }
    let node = matches
        .first()
        .copied()
        .ok_or_else(|| format!("text node `{text_exact}` not found in layout_nodes()"))?;
    let mut clipped = false;
    let mut cur = node.parent;
    while let Some(ancestor) = by_id.get(&cur) {
        if (ancestor.clips || ancestor.scroll.is_some())
            && ancestor.bounds.intersect(&node.bounds) != node.bounds
        {
            clipped = true;
            break;
        }
        cur = ancestor.parent;
    }
    Ok(RectInfo {
        bounds: node.bounds,
        hidden: node.hidden,
        clipped,
    })
}

fn describe_clipping_ancestors(app: &Headless, selector: &str) -> String {
    let Ok(Some(vl)) = app.screen().layout(selector) else {
        return "selector not found".to_owned();
    };
    let nodes = app.screen().layout_nodes();
    let by_id: HashMap<NodeId, &LayoutNode> = nodes.iter().map(|n| (n.id, n)).collect();
    let Some(node) = nodes.iter().find(|n| !n.hidden && n.bounds == vl.bounds) else {
        return "node not found".to_owned();
    };
    let mut clips = Vec::new();
    let mut cur = node.parent;
    while let Some(ancestor) = by_id.get(&cur) {
        if (ancestor.clips || ancestor.scroll.is_some())
            && ancestor.bounds.intersect(&node.bounds) != node.bounds
        {
            clips.push(format!(
                "ancestor(id={},kind={:?},clips={},scroll={},bounds={})",
                ancestor.id,
                ancestor.kind,
                ancestor.clips,
                ancestor.scroll.is_some(),
                fmt_bounds(ancestor.bounds)
            ));
        }
        cur = ancestor.parent;
    }
    clips.join("; ")
}

fn find_text_nodes<'a>(nodes: &'a [LayoutNode], needle: &str) -> Vec<&'a LayoutNode> {
    nodes
        .iter()
        .filter(|n| !n.hidden && n.text.as_ref().is_some_and(|t| t.text.text == needle))
        .collect()
}

fn find_text_node_nearest_x<'a>(
    nodes: &'a [LayoutNode],
    needle: &str,
    target_x: f32,
) -> Option<&'a LayoutNode> {
    find_text_nodes(nodes, needle).into_iter().min_by(|a, b| {
        let da = (a.bounds.left().0 - target_x).abs();
        let db = (b.bounds.left().0 - target_x).abs();
        da.total_cmp(&db)
    })
}

fn node_is_clipped_by_non_scroll_ancestor(
    node: &LayoutNode,
    by_id: &HashMap<NodeId, &LayoutNode>,
) -> bool {
    let mut cur = node.parent;
    while let Some(ancestor) = by_id.get(&cur) {
        if ancestor.clips
            && ancestor.scroll.is_none()
            && ancestor.bounds.intersect(&node.bounds) != node.bounds
        {
            return true;
        }
        cur = ancestor.parent;
    }
    false
}

#[test]
fn geom_01_global_tree_sanity_desktop_light() -> Result<(), String> {
    let mut app = desktop_light()?;
    app.wait_for("Introduction")?;
    assert_tree_sanity(&app, "desktop-light-1440x900")
}

#[test]
fn geom_02_global_tree_sanity_desktop_dark() -> Result<(), String> {
    let mut app = desktop_dark()?;
    app.wait_for("Introduction")?;
    assert_tree_sanity(&app, "desktop-dark-env-1440x900")?;

    let mut toggled = desktop_light()?;
    toggled.wait_for("Introduction")?;
    toggled.press("id:theme-toggle")?;
    toggled.fast_forward(Duration::from_millis(2600))?;
    assert_tree_sanity(&toggled, "desktop-dark-toggled-1440x900")
}

#[test]
fn geom_03_global_tree_sanity_compact_mobile() -> Result<(), String> {
    let mut app = compact_mobile()?;
    app.wait_for("Introduction")?;
    assert_tree_sanity(&app, "compact-mobile-430x932")
}

#[test]
fn geom_04_three_column_chrome_non_overlap_desktop() -> Result<(), String> {
    let mut app = desktop_light()?;
    app.wait_for("Introduction")?;
    let nodes = app.screen().layout_nodes();

    let sidebar_node = find_text_node_nearest_x(&nodes, "Framework", 120.0)
        .ok_or_else(|| "left sidebar `Framework` node not found".to_owned())?;
    let toc_node = find_text_node_nearest_x(&nodes, "On this page", 1250.0)
        .ok_or_else(|| "right TOC `On this page` node not found".to_owned())?;
    let article_heading = find_text_node_nearest_x(&nodes, "Introduction", 600.0)
        .ok_or_else(|| "main article `Introduction` node not found".to_owned())?;
    let article_eyebrow = find_text_node_nearest_x(&nodes, "Get started", 600.0)
        .ok_or_else(|| "article eyebrow `Get started` node not found".to_owned())?;
    let header_theme = require_layout(&app, "id:theme-toggle")?;
    let header_docs = require_layout(&app, "id:dock-docs-trigger")?;
    let header_bottom = header_theme
        .bounds
        .bottom()
        .0
        .max(header_docs.bounds.bottom().0);

    let sidebar_wide = find_text_node_nearest_x(&nodes, "Slide to Confirm", 120.0)
        .ok_or_else(|| "left sidebar `Slide to Confirm` node not found".to_owned())?;
    let sidebar_right = sidebar_node
        .bounds
        .right()
        .0
        .max(sidebar_wide.bounds.right().0);
    ensure(
        sidebar_right <= article_heading.bounds.left().0,
        format!(
            "left sidebar overlaps main article: sidebar_right={sidebar_right:.1} framework={} slide_to_confirm={} article={}",
            fmt_bounds(sidebar_node.bounds),
            fmt_bounds(sidebar_wide.bounds),
            fmt_bounds(article_heading.bounds)
        ),
    )?;
    ensure(
        article_heading.bounds.right().0 <= toc_node.bounds.left().0,
        format!(
            "main article heading overlaps right TOC: article={} toc={}",
            fmt_bounds(article_heading.bounds),
            fmt_bounds(toc_node.bounds)
        ),
    )?;

    let hero_btn = require_layout(&app, "id:demo-button-play")?;
    ensure(
        sidebar_node.bounds.right().0 <= hero_btn.bounds.left().0
            && hero_btn.bounds.right().0 <= toc_node.bounds.left().0,
        format!(
            "main column hero tile button outside middle column: sidebar={} hero={} toc={}",
            fmt_bounds(sidebar_node.bounds),
            fmt_bounds(hero_btn.bounds),
            fmt_bounds(toc_node.bounds)
        ),
    )?;
    ensure(
        header_bottom <= article_eyebrow.bounds.top().0,
        format!(
            "header bottom ({header_bottom:.1}) overlaps `Get started` eyebrow ({})",
            fmt_bounds(article_eyebrow.bounds)
        ),
    )?;
    Ok(())
}

#[test]
fn geom_05_markdown_dialog_anti_collapse() -> Result<(), String> {
    let mut app = desktop_light()?;
    app.wait_for("id:markdown-button")?;
    app.press("id:markdown-button")?;
    app.wait_for("introduction.md")?;

    let title_vl = require_layout(&app, "text:introduction.md")?;
    ensure(
        !title_vl.hidden && !title_vl.clipped,
        format!(
            "markdown dialog title `introduction.md` hidden or clipped: {} | clipping_ancestors={}",
            fmt_layout("introduction.md", title_vl),
            describe_clipping_ancestors(&app, "text:introduction.md")
        ),
    )?;
    let close_vl = require_layout(&app, "label:Close Markdown preview")?;
    ensure(
        !close_vl.hidden
            && !close_vl.clipped
            && close_vl.bounds.size.width.0 > 0.0
            && close_vl.bounds.size.height.0 > 0.0,
        format!(
            "markdown close button collapsed or clipped: {} | clipping_ancestors={}",
            fmt_layout("close", close_vl),
            describe_clipping_ancestors(&app, "label:Close Markdown preview")
        ),
    )?;
    assert_within_viewport("Close Markdown preview", close_vl, DESKTOP_W, DESKTOP_H)?;

    let nodes = app.screen().layout_nodes();
    let by_id: HashMap<NodeId, &LayoutNode> = nodes.iter().map(|n| (n.id, n)).collect();
    let md_body = nodes
        .iter()
        .filter(|n| {
            !n.hidden
                && n.text
                    .as_ref()
                    .is_some_and(|t| t.text.text.contains("# Introduction"))
        })
        .max_by(|a, b| a.bounds.size.height.0.total_cmp(&b.bounds.size.height.0));

    let body_node = md_body.ok_or_else(|| {
        "markdown dialog body containing `# Introduction` not found in layout_nodes()".to_owned()
    })?;

    let mut scroll_parent: Option<&LayoutNode> = None;
    let mut cur = body_node.parent;
    while let Some(ancestor) = by_id.get(&cur) {
        if ancestor.kind == ViewKind::Scroll {
            scroll_parent = Some(*ancestor);
            break;
        }
        cur = ancestor.parent;
    }

    let target = scroll_parent.unwrap_or(body_node);
    ensure(
        !target.hidden,
        format!(
            "markdown dialog body/scroll is hidden: {}",
            fmt_bounds(target.bounds)
        ),
    )?;
    ensure(
        target.bounds.size.height.0 >= 250.0 && target.bounds.size.width.0 >= 400.0,
        format!(
            "markdown dialog body/scroll collapsed (expected w>=400, h>=250): target={} body_text={}",
            fmt_bounds(target.bounds),
            fmt_bounds(body_node.bounds)
        ),
    )?;
    assert_bounds_within_viewport(
        "Markdown dialog body/scroll",
        target.bounds,
        DESKTOP_W,
        DESKTOP_H,
    )
}

#[test]
fn geom_06_select_floating_label_anti_overlap() -> Result<(), String> {
    let mut app = desktop_light()?;
    app.wait_for("id:demo-select-delivery")?;

    let trigger = scroll_selector_into_view(&mut app, "id:demo-select-delivery", DESKTOP_H)?;
    let label = require_layout(&app, "text:Delivery")?;
    ensure(
        !label.hidden && !label.clipped,
        format!(
            "Delivery label hidden or clipped: {}",
            fmt_layout("Delivery", label)
        ),
    )?;
    ensure(
        label.bounds.bottom().0 <= trigger.bounds.top().0 - 4.0,
        format!(
            "Select floating label `Delivery` does not clear trigger by >=4pt: label={} trigger={}",
            fmt_bounds(label.bounds),
            fmt_bounds(trigger.bounds)
        ),
    )
}

#[test]
fn geom_07_input_floating_label_and_error_anti_overlap() -> Result<(), String> {
    let mut app = desktop_light()?;
    app.wait_for("label:Email")?;

    let input_rest = scroll_selector_into_view(&mut app, "label:Email", DESKTOP_H)?;
    let label_rest = require_layout(&app, "text:Email")?;
    ensure(
        !label_rest.hidden && !label_rest.clipped,
        format!(
            "Email label hidden/clipped at rest: {}",
            fmt_layout("Email", label_rest)
        ),
    )?;
    ensure(
        label_rest.bounds.bottom().0 <= input_rest.bounds.top().0 - 4.0,
        format!(
            "Input floating label `Email` at rest overlaps or crowds input: label={} input={}",
            fmt_bounds(label_rest.bounds),
            fmt_bounds(input_rest.bounds)
        ),
    )?;

    app.type_text("label:Email", "bad")?;
    app.press("id:demo-input-subscribe")?;
    app.wait_for("Enter a valid email address.")?;

    let input_err = require_layout(&app, "label:Email")?;
    let label_err = require_layout(&app, "text:Email")?;
    let error_vl = require_layout(&app, "Enter a valid email address.")?;
    let subscribe_vl = require_layout(&app, "id:demo-input-subscribe")?;

    ensure(
        !error_vl.hidden && !error_vl.clipped && error_vl.bounds.size.height.0 >= 16.0,
        format!(
            "Input error message must be visible, unclipped, h>=16: {}",
            fmt_layout("error", error_vl)
        ),
    )?;
    ensure(
        label_err.bounds.bottom().0 <= input_err.bounds.top().0 - 4.0,
        format!(
            "Input `Email` label dropped into input during error state: label={} input={} error={}",
            fmt_bounds(label_err.bounds),
            fmt_bounds(input_err.bounds),
            fmt_bounds(error_vl.bounds)
        ),
    )?;
    ensure(
        subscribe_vl.bounds.top().0 >= error_vl.bounds.bottom().0 - 2.0,
        format!(
            "Input `Subscribe` button overlaps error message (expected subscribe.top >= error.bottom - 2): error={} subscribe={}",
            fmt_bounds(error_vl.bounds),
            fmt_bounds(subscribe_vl.bounds)
        ),
    )
}

#[test]
fn geom_08_search_rest_margin_and_expanded_non_clipping() -> Result<(), String> {
    let mut app = desktop_light()?;
    app.wait_for("label:Search")?;

    let search_rest = scroll_selector_into_view(&mut app, "label:Search", DESKTOP_H)?;
    let nodes_rest = app.screen().layout_nodes();
    let by_id_rest: HashMap<NodeId, &LayoutNode> = nodes_rest.iter().map(|n| (n.id, n)).collect();
    let search_input_node = nodes_rest
        .iter()
        .find(|n| !n.hidden && n.kind == ViewKind::Input && n.bounds == search_rest.bounds)
        .ok_or_else(|| {
            format!(
                "Search input LayoutNode not found matching bounds {}",
                fmt_bounds(search_rest.bounds)
            )
        })?;

    let mut tile_bounds: Option<Bounds<Points>> = None;
    let mut cur = search_input_node.parent;
    while let Some(ancestor) = by_id_rest.get(&cur) {
        if ancestor.clips
            && ancestor.scroll.is_none()
            && ancestor.bounds.size.width.0 >= 250.0
            && ancestor.bounds.size.height.0 >= 200.0
        {
            tile_bounds = Some(ancestor.bounds);
            break;
        }
        cur = ancestor.parent;
    }
    let tile = tile_bounds.ok_or_else(|| {
        format!(
            "Could not locate enclosing clipping tile container for #14 Search (search={})",
            fmt_bounds(search_rest.bounds)
        )
    })?;
    ensure(
        search_rest.bounds.left().0 >= tile.left().0 + 8.0
            && search_rest.bounds.right().0 <= tile.right().0 - 8.0,
        format!(
            "Search bar lacks >=8pt horizontal breathing margin inside tile: search={} tile={}",
            fmt_bounds(search_rest.bounds),
            fmt_bounds(tile)
        ),
    )?;

    app.press("label:Search")?;
    app.type_text("label:Search", "n")?;
    app.fast_forward(Duration::from_millis(600))?;
    app.wait_for("Notes")?;
    app.wait_for("Nawawi forty hadith.pdf")?;
    app.wait_for("New note")?;

    let notes_vl = require_layout(&app, "Notes")?;
    let nawawi_vl = require_layout(&app, "Nawawi forty hadith.pdf")?;
    let new_note_vl = require_layout(&app, "New note")?;

    let nodes_exp = app.screen().layout_nodes();
    let by_id_exp: HashMap<NodeId, &LayoutNode> = nodes_exp.iter().map(|n| (n.id, n)).collect();
    for (name, vl) in [
        ("Notes", notes_vl),
        ("Nawawi forty hadith.pdf", nawawi_vl),
        ("New note", new_note_vl),
    ] {
        ensure(
            !vl.hidden && !vl.clipped && vl.bounds.size.height.0 >= 16.0,
            format!(
                "Expanded search item `{name}` hidden/clipped/collapsed: {}",
                fmt_layout(name, vl)
            ),
        )?;
        if let Some(node) = find_text_nodes(&nodes_exp, name).first().copied() {
            ensure(
                !node_is_clipped_by_non_scroll_ancestor(node, &by_id_exp),
                format!(
                    "Expanded search item `{name}` clipped by enclosing tile container: {}",
                    fmt_bounds(node.bounds)
                ),
            )?;
        }
    }

    assert_vertical_non_overlap(
        "#14 Search expanded results",
        &[
            ("Notes", notes_vl),
            ("Nawawi forty hadith.pdf", nawawi_vl),
            ("New note", new_note_vl),
        ],
    )
}

#[test]
fn geom_09_select_overlay_anti_clipping_and_non_overlap() -> Result<(), String> {
    let mut app = desktop_light()?;
    app.wait_for("id:demo-select-delivery")?;
    scroll_selector_into_view(&mut app, "id:demo-select-delivery", DESKTOP_H)?;

    app.press("id:demo-select-delivery")?;
    app.wait_for("Express")?;

    let labels = ["Standard", "Express", "Same day", "Pickup (closed today)"];
    let mut rows = Vec::with_capacity(labels.len());
    for label in labels {
        let vl = require_layout(&app, label)?;
        assert_visible_row(label, vl, DESKTOP_W, DESKTOP_H)?;
        rows.push((label, vl));
    }
    assert_vertical_non_overlap("#09 Select options", &rows)
}

#[test]
fn geom_10_dropdown_menu_overlay_anti_clipping_and_non_overlap() -> Result<(), String> {
    let mut app = desktop_light()?;
    app.wait_for("id:demo-dropdown-menu")?;
    scroll_selector_into_view(&mut app, "id:demo-dropdown-menu", DESKTOP_H)?;

    app.press("id:demo-dropdown-menu")?;
    app.wait_for("Duplicate")?;

    let labels = ["Rename", "Duplicate", "Share", "Delete"];
    let mut rows = Vec::with_capacity(labels.len());
    for label in labels {
        let vl = require_layout(&app, label)?;
        assert_visible_row(label, vl, DESKTOP_W, DESKTOP_H)?;
        rows.push((label, vl));
    }
    assert_vertical_non_overlap("#11 Dropdown Menu items", &rows)
}

#[test]
fn geom_11_popover_overlay_anti_clipping_and_non_overlap() -> Result<(), String> {
    let mut app = desktop_light()?;
    app.wait_for("id:demo-popover")?;
    scroll_selector_into_view(&mut app, "id:demo-popover", DESKTOP_H)?;

    app.press("id:demo-popover")?;
    app.wait_for("We will send one notification, then leave you alone.")?;

    let tonight = require_layout(&app, "text:Tonight at 8")?;
    let in_an_hour = find_text_layout(&app, "In an hour", Some(tonight.bounds.top().0))?;
    let tomorrow = require_layout(&app, "text:Tomorrow morning")?;
    let rows = [
        ("In an hour", in_an_hour),
        ("Tonight at 8", tonight),
        ("Tomorrow morning", tomorrow),
    ];
    for (label, vl) in rows {
        assert_visible_row(label, vl, DESKTOP_W, DESKTOP_H)?;
    }
    assert_vertical_non_overlap("#12 Popover actions", &rows)
}

#[test]
fn geom_12_menu_and_submenu_overlay_anti_clipping_and_non_overlap() -> Result<(), String> {
    let mut app = desktop_light()?;
    app.wait_for("id:demo-menu")?;
    scroll_selector_into_view(&mut app, "id:demo-menu", DESKTOP_H)?;

    app.press("id:demo-menu")?;
    app.wait_for("Move to")?;

    let root_labels = [
        ("Save to library", "text:Save to library"),
        ("Share", "text:Share"),
        ("Download", "text:Download"),
        ("Move to", "text:Move to"),
        ("Delete", "text:Delete"),
    ];
    let mut root_rows = Vec::with_capacity(root_labels.len());
    for (name, sel) in root_labels {
        let vl = require_layout(&app, sel)?;
        assert_visible_row(name, vl, DESKTOP_W, DESKTOP_H)?;
        root_rows.push((name, vl));
    }
    assert_vertical_non_overlap("#13 Menu root items", &root_rows)?;

    app.press("text:Move to")?;
    app.wait_for("text:Archive")?;

    let sub_labels = [
        ("Favourites", "text:Favourites"),
        ("Archive", "text:Archive"),
        ("New folder…", "text:New folder…"),
    ];
    let mut sub_rows = Vec::with_capacity(sub_labels.len());
    for (name, sel) in sub_labels {
        let vl = require_layout(&app, sel)?;
        assert_visible_row(name, vl, DESKTOP_W, DESKTOP_H)?;
        sub_rows.push((name, vl));
    }
    assert_vertical_non_overlap("#13 Menu submenu items", &sub_rows)
}

#[test]
fn geom_13_dialog_overlay_anti_clipping_and_non_overlap() -> Result<(), String> {
    let mut app = desktop_light()?;
    app.wait_for("id:demo-dialog-trigger")?;
    scroll_selector_into_view(&mut app, "id:demo-dialog-trigger", DESKTOP_H)?;

    app.press("id:demo-dialog-trigger")?;
    app.wait_for("Rename Board")?;

    let title_vl = require_layout(&app, "text:Rename Board")?;
    let input_vl = require_layout(&app, "label:Board name")?;
    let cancel_vl = require_layout(&app, "text:Cancel")?;
    let save_vl = require_layout(&app, "text:Save")?;

    for (name, sel, vl) in [
        ("Rename Board", "text:Rename Board", title_vl),
        ("label:Board name", "label:Board name", input_vl),
        ("Cancel", "text:Cancel", cancel_vl),
        ("Save", "text:Save", save_vl),
    ] {
        assert_visible_row(name, vl, DESKTOP_W, DESKTOP_H).map_err(|err| {
            format!(
                "{err} | clipping_ancestors={}",
                describe_clipping_ancestors(&app, sel)
            )
        })?;
    }
    assert_vertical_non_overlap(
        "#16 Dialog vertical stack",
        &[
            ("Rename Board", title_vl),
            ("label:Board name", input_vl),
            ("Save", save_vl),
        ],
    )?;
    ensure(
        cancel_vl.bounds.right().0 <= save_vl.bounds.left().0 + 0.5
            || save_vl.bounds.right().0 <= cancel_vl.bounds.left().0 + 0.5
            || cancel_vl.bounds.bottom().0 <= save_vl.bounds.top().0 + 0.5,
        format!(
            "#16 Dialog Cancel and Save buttons overlap: cancel={} save={}",
            fmt_bounds(cancel_vl.bounds),
            fmt_bounds(save_vl.bounds)
        ),
    )
}

#[test]
fn geom_14_toast_overlay_anti_clipping_and_non_overlap() -> Result<(), String> {
    let mut app = desktop_light()?;
    app.wait_for("id:demo-toast-notify")?;
    scroll_selector_into_view(&mut app, "id:demo-toast-notify", DESKTOP_H)?;

    app.press("id:demo-toast-notify")?;
    app.wait_for("Message sent")?;

    let title_vl = require_layout(&app, "text:Message sent")?;
    let undo_vl = require_layout(&app, "text:Undo")?;
    assert_visible_row("Toast title", title_vl, DESKTOP_W, DESKTOP_H)?;
    assert_visible_row("Toast Undo", undo_vl, DESKTOP_W, DESKTOP_H)?;

    let overlaps = title_vl.bounds.intersect(&undo_vl.bounds).size.width.0 > 0.5
        && title_vl.bounds.intersect(&undo_vl.bounds).size.height.0 > 0.5;
    ensure(
        !overlaps,
        format!(
            "#18 Toast title and Undo action overlap: title={} undo={}",
            fmt_bounds(title_vl.bounds),
            fmt_bounds(undo_vl.bounds)
        ),
    )
}

fn collect_descendants<'a>(
    nodes: &'a [LayoutNode],
    by_id: &HashMap<NodeId, &'a LayoutNode>,
    root_id: NodeId,
) -> Vec<&'a LayoutNode> {
    nodes
        .iter()
        .filter(|node| {
            if node.hidden || node.id == root_id {
                return false;
            }
            let mut cur = node.parent;
            while let Some(ancestor) = by_id.get(&cur) {
                if ancestor.id == root_id {
                    return true;
                }
                cur = ancestor.parent;
            }
            false
        })
        .collect()
}

fn find_layout_node_for_rect<'a>(
    nodes: &'a [LayoutNode],
    selector: &str,
    bounds: Bounds<Points>,
) -> Option<&'a LayoutNode> {
    if let Some(tid) = selector.strip_prefix("id:")
        && let Some(found) = nodes
            .iter()
            .find(|n| !n.hidden && n.test_id.as_deref() == Some(tid))
    {
        return Some(found);
    }
    nodes.iter().find(|n| !n.hidden && n.bounds == bounds)
}

fn assert_track_physical_children_contained(
    app: &Headless,
    context: &str,
    selector: &str,
    restrict_to_inner_pill: bool,
) -> Result<(), String> {
    let outer_vl = require_layout(app, selector)?;
    ensure(
        !outer_vl.hidden && !outer_vl.clipped,
        format!(
            "{context}: track `{selector}` hidden or clipped: {}",
            fmt_layout(selector, outer_vl)
        ),
    )?;
    let nodes = app.screen().layout_nodes();
    let by_id: HashMap<NodeId, &LayoutNode> = nodes.iter().map(|n| (n.id, n)).collect();
    let outer_node = find_layout_node_for_rect(&nodes, selector, outer_vl.bounds)
        .ok_or_else(|| format!("{context}: track LayoutNode for `{selector}` not found"))?;
    let mut descendants = collect_descendants(&nodes, &by_id, outer_node.id);
    if descendants.is_empty()
        && let Some(parent) = by_id.get(&outer_node.parent)
    {
        descendants = collect_descendants(&nodes, &by_id, parent.id)
            .into_iter()
            .filter(|n| {
                n.id != outer_node.id
                    && n.kind != ViewKind::Text
                    && n.bounds.size.height.0 <= outer_vl.bounds.size.height.0 + 4.0
                    && n.bounds.bottom().0 >= outer_vl.bounds.top().0 - 4.0
                    && n.bounds.top().0 <= outer_vl.bounds.bottom().0 + 4.0
            })
            .collect();
    }
    let track_bounds = if restrict_to_inner_pill {
        descendants
            .iter()
            .filter(|n| {
                n.kind == ViewKind::View
                    && (36.0..=88.0).contains(&n.bounds.size.width.0)
                    && (20.0..=44.0).contains(&n.bounds.size.height.0)
                    && n.bounds.size.width.0 > n.bounds.size.height.0
            })
            .max_by(|a, b| a.bounds.size.width.0.total_cmp(&b.bounds.size.width.0))
            .map_or(outer_vl.bounds, |n| n.bounds)
    } else {
        outer_vl.bounds
    };
    let physical_children: Vec<&LayoutNode> = descendants
        .into_iter()
        .filter(|child| {
            let cb = child.bounds;
            cb.size.width.0 > 0.0
                && cb.size.height.0 > 0.0
                && cb.size.height.0 <= track_bounds.size.height.0 + 2.0
                && cb.size.width.0 <= track_bounds.size.width.0 + 2.0
                && cb != track_bounds
        })
        .collect();
    ensure(
        !physical_children.is_empty(),
        format!(
            "{context}: track `{selector}` ({}) has zero physical inner thumb/child nodes",
            fmt_bounds(track_bounds)
        ),
    )?;
    for child in physical_children {
        let cb = child.bounds;
        ensure(
            cb.left().0 >= track_bounds.left().0 - 1.0
                && cb.right().0 <= track_bounds.right().0 + 1.0,
            format!(
                "{context}: physical child id={} kind={:?} test_id={:?} escaped track horizontal bounds: child={} track={}",
                child.id,
                child.kind,
                child.test_id,
                fmt_bounds(cb),
                fmt_bounds(track_bounds)
            ),
        )?;
        ensure(
            !node_is_clipped_by_non_scroll_ancestor(child, &by_id),
            format!(
                "{context}: physical child id={} kind={:?} test_id={:?} clipped inside track: child={} track={}",
                child.id,
                child.kind,
                child.test_id,
                fmt_bounds(cb),
                fmt_bounds(track_bounds)
            ),
        )?;
    }
    Ok(())
}

fn assert_pill_contained_in_tile(
    app: &mut Headless,
    context: &str,
    input_selector: &str,
) -> Result<(), String> {
    let input_vl = scroll_selector_into_view(app, input_selector, DESKTOP_H)?;
    ensure(
        !input_vl.hidden && !input_vl.clipped,
        format!(
            "{context}: input `{input_selector}` hidden or clipped: {}",
            fmt_layout(input_selector, input_vl)
        ),
    )?;
    let nodes = app.screen().layout_nodes();
    let by_id: HashMap<NodeId, &LayoutNode> = nodes.iter().map(|n| (n.id, n)).collect();
    let input_node = nodes
        .iter()
        .find(|n| !n.hidden && n.kind == ViewKind::Input && n.bounds == input_vl.bounds)
        .ok_or_else(|| {
            format!(
                "{context}: Input LayoutNode not found matching {}",
                fmt_bounds(input_vl.bounds)
            )
        })?;
    let mut tile_node: Option<&LayoutNode> = None;
    let mut cur = input_node.parent;
    while let Some(ancestor) = by_id.get(&cur) {
        if ancestor.clips
            && ancestor.scroll.is_none()
            && ancestor.bounds.size.width.0 >= 250.0
            && ancestor.bounds.size.height.0 >= 200.0
        {
            tile_node = Some(*ancestor);
            break;
        }
        cur = ancestor.parent;
    }
    let tile = tile_node.ok_or_else(|| {
        format!(
            "{context}: enclosing clipping tile not found for `{input_selector}` ({})",
            fmt_bounds(input_vl.bounds)
        )
    })?;
    let mut pill_chain = vec![input_node];
    let mut walk = input_node.parent;
    while let Some(ancestor) = by_id.get(&walk) {
        if ancestor.id == tile.id {
            break;
        }
        if ancestor.bounds.size.height.0 <= 88.0 {
            pill_chain.push(*ancestor);
        }
        walk = ancestor.parent;
    }
    for pill in pill_chain {
        ensure(
            pill.bounds.left().0 >= tile.bounds.left().0 + 8.0
                && pill.bounds.right().0 <= tile.bounds.right().0 - 8.0,
            format!(
                "{context}: pill node id={} kind={:?} lacks >=8pt horizontal margin inside tile: pill={} tile={}",
                pill.id,
                pill.kind,
                fmt_bounds(pill.bounds),
                fmt_bounds(tile.bounds)
            ),
        )?;
        ensure(
            !node_is_clipped_by_non_scroll_ancestor(pill, &by_id),
            format!(
                "{context}: pill node id={} kind={:?} is clipped by tile: pill={} tile={}",
                pill.id,
                pill.kind,
                fmt_bounds(pill.bounds),
                fmt_bounds(tile.bounds)
            ),
        )?;
    }
    Ok(())
}

#[test]
fn geom_15_slide_to_confirm_track_bounds_containment() -> Result<(), String> {
    let mut app = desktop_light()?;
    app.wait_for("id:demo-slide-confirm")?;
    scroll_selector_into_view(&mut app, "id:demo-slide-confirm", DESKTOP_H)?;
    assert_track_physical_children_contained(
        &app,
        "#04 Slide to Confirm (rest)",
        "id:demo-slide-confirm",
        false,
    )?;

    let deltas = [-500.0_f32, -100.0, 60.0, 240.0, 500.0];
    for dx in deltas {
        app.drag(
            "id:demo-slide-confirm",
            point(px(dx), px(0.0)),
            DragOptions::default(),
        )?;
        let label = format!("#04 Slide to Confirm (drag dx={dx:.0})");
        assert_track_physical_children_contained(&app, &label, "id:demo-slide-confirm", false)?;
        if app.screen().shows("Stopped") {
            app.run_for(Duration::from_millis(2700))?;
            app.wait_for("Slide to stop")?;
            assert_track_physical_children_contained(
                &app,
                "#04 Slide to Confirm (post-reset)",
                "id:demo-slide-confirm",
                false,
            )?;
        }
    }
    Ok(())
}

fn assert_slider_thumb_within_track(app: &Headless, context: &str) -> Result<(), String> {
    let thumb_vl = require_layout(app, "role:adjustable[Brightness]")?;
    ensure(
        !thumb_vl.hidden && !thumb_vl.clipped,
        format!(
            "{context}: slider thumb hidden or clipped: {}",
            fmt_layout("role:adjustable[Brightness]", thumb_vl)
        ),
    )?;
    let nodes = app.screen().layout_nodes();
    let by_id: HashMap<NodeId, &LayoutNode> = nodes.iter().map(|n| (n.id, n)).collect();
    let thumb_node =
        find_layout_node_for_rect(&nodes, "role:adjustable[Brightness]", thumb_vl.bounds)
            .ok_or_else(|| format!("{context}: slider thumb LayoutNode not found"))?;
    let mut track_node: Option<&LayoutNode> = None;
    let mut cur = thumb_node.parent;
    while let Some(ancestor) = by_id.get(&cur) {
        if ancestor.bounds.size.width.0 > thumb_vl.bounds.size.width.0 + 40.0
            && ancestor.bounds.size.height.0 <= 80.0
        {
            track_node = Some(*ancestor);
            break;
        }
        cur = ancestor.parent;
    }
    let track = track_node.ok_or_else(|| {
        format!(
            "{context}: enclosing slider track not found above thumb ({})",
            fmt_bounds(thumb_vl.bounds)
        )
    })?;
    ensure(
        thumb_vl.bounds.left().0 >= track.bounds.left().0 - 1.0
            && thumb_vl.bounds.right().0 <= track.bounds.right().0 + 1.0,
        format!(
            "{context}: slider thumb escaped track horizontal bounds: thumb={} track={}",
            fmt_bounds(thumb_vl.bounds),
            fmt_bounds(track.bounds)
        ),
    )
}

#[test]
fn geom_16_slider_track_bounds_containment() -> Result<(), String> {
    let mut app = desktop_light()?;
    app.wait_for("role:adjustable[Brightness]")?;
    scroll_selector_into_view(&mut app, "role:adjustable[Brightness]", DESKTOP_H)?;
    assert_slider_thumb_within_track(&app, "#06 Slider (rest)")?;

    for dx in [-500.0_f32, 500.0] {
        app.drag(
            "role:adjustable[Brightness]",
            point(px(dx), px(0.0)),
            DragOptions::default(),
        )?;
        let label = format!("#06 Slider (drag dx={dx:.0})");
        assert_slider_thumb_within_track(&app, &label)?;
    }
    Ok(())
}

#[test]
fn geom_17_switch_track_bounds_containment() -> Result<(), String> {
    let mut app = desktop_light()?;
    app.wait_for("role:switch")?;
    scroll_selector_into_view(&mut app, "role:switch", DESKTOP_H)?;
    assert_track_physical_children_contained(&app, "#07 Switch (initial ON)", "role:switch", true)?;

    app.press("role:switch")?;
    app.run_for(Duration::from_millis(400))?;
    assert_track_physical_children_contained(
        &app,
        "#07 Switch (toggled OFF)",
        "role:switch",
        true,
    )?;

    app.press("role:switch")?;
    app.run_for(Duration::from_millis(400))?;
    assert_track_physical_children_contained(
        &app,
        "#07 Switch (toggled back ON)",
        "role:switch",
        true,
    )
}

#[test]
fn geom_18_search_and_input_pill_tile_containment() -> Result<(), String> {
    let mut app = desktop_light()?;
    app.wait_for("label:Search")?;
    assert_pill_contained_in_tile(&mut app, "#14 Search pill", "label:Search")?;
    assert_pill_contained_in_tile(&mut app, "#15 Input pill", "label:Email")
}
