//! Clean 24x24 stroke icon definitions for chrome and all 21 showcase demos.

/// Standard UI stroke icons (`24x24` viewBox, `currentColor` stroke).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconName {
    /// Play media triangle.
    Play,
    /// Pause double bars.
    Pause,
    /// Arrow pointing right.
    ArrowRight,
    /// Arrow pointing left.
    ArrowLeft,
    /// Arrow pointing up.
    ArrowUp,
    /// External link arrow pointing up-right.
    ArrowUpRight,
    /// Downward chevron.
    ChevronDown,
    /// Rightward chevron.
    ChevronRight,
    /// Upward chevron.
    ChevronUp,
    /// Checkmark tick.
    Check,
    /// Copy overlapping sheets.
    Copy,
    /// Document with lines.
    FileText,
    /// Light mode sun.
    Sun,
    /// Dark mode crescent moon.
    Moon,
    /// Circular refresh arrow.
    RefreshCw,
    /// Analog clock face.
    Clock,
    /// Alarm clock with bells.
    AlarmClock,
    /// Weather cloud.
    Cloud,
    /// Location map pin.
    MapPin,
    /// Low brightness icon.
    BrightnessLow,
    /// High brightness icon.
    BrightnessHigh,
    /// Horizontal ellipsis dots.
    MoreHorizontal,
    /// Archive box.
    Archive,
    /// Report flag.
    Flag,
    /// Notification bell.
    Bell,
    /// Magnifying glass search.
    Search,
    /// Envelope mail.
    Mail,
    /// Padlock.
    Lock,
    /// Close cross.
    X,
    /// Plus sign.
    Plus,
    /// Minus sign.
    Minus,
    /// Share arrow.
    Share,
    /// Download tray arrow.
    Download,
    /// Folder container.
    Folder,
    /// Trash bin.
    Trash,
    /// Sparkles stars.
    Sparkles,
    /// Pencil edit.
    Edit,
    /// Duplicate plus sheet.
    CopyPlus,
    /// Bookmark ribbon.
    Bookmark,
    /// Visibility eye.
    Eye,
    /// Muted bell.
    BellOff,
    /// Label tag.
    Tag,
    /// Hamburger menu lines.
    Menu,
}

impl IconName {
    /// Exhaustive list of every stroke icon variant.
    pub const ALL: &[Self] = &[
        Self::Play,
        Self::Pause,
        Self::ArrowRight,
        Self::ArrowLeft,
        Self::ArrowUp,
        Self::ArrowUpRight,
        Self::ChevronDown,
        Self::ChevronRight,
        Self::ChevronUp,
        Self::Check,
        Self::Copy,
        Self::FileText,
        Self::Sun,
        Self::Moon,
        Self::RefreshCw,
        Self::Clock,
        Self::AlarmClock,
        Self::Cloud,
        Self::MapPin,
        Self::BrightnessLow,
        Self::BrightnessHigh,
        Self::MoreHorizontal,
        Self::Archive,
        Self::Flag,
        Self::Bell,
        Self::Search,
        Self::Mail,
        Self::Lock,
        Self::X,
        Self::Plus,
        Self::Minus,
        Self::Share,
        Self::Download,
        Self::Folder,
        Self::Trash,
        Self::Sparkles,
        Self::Edit,
        Self::CopyPlus,
        Self::Bookmark,
        Self::Eye,
        Self::BellOff,
        Self::Tag,
        Self::Menu,
    ];
}

fn inner_paths(name: IconName) -> &'static str {
    match name {
        IconName::Play => {
            r#"<polygon points="6 4 20 12 6 20 6 4" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/>"#
        }
        IconName::Pause => {
            r#"<rect x="6" y="4" width="4" height="16" rx="1" fill="currentColor"/><rect x="14" y="4" width="4" height="16" rx="1" fill="currentColor"/>"#
        }
        IconName::ArrowRight => r#"<path d="M5 12h14"/><path d="m12 5 7 7-7 7"/>"#,
        IconName::ArrowLeft => r#"<path d="M19 12H5"/><path d="m12 19-7-7 7-7"/>"#,
        IconName::ArrowUp => r#"<path d="M12 19V5"/><path d="m5 12 7-7 7 7"/>"#,
        IconName::ArrowUpRight => r#"<path d="M7 17 17 7"/><path d="M7 7h10v10"/>"#,
        IconName::ChevronDown => r#"<path d="m6 9 6 6 6-6"/>"#,
        IconName::ChevronRight => r#"<path d="m9 18 6-6-6-6"/>"#,
        IconName::ChevronUp => r#"<path d="m18 15-6-6-6 6"/>"#,
        IconName::Check => r#"<path d="M20 6 9 17l-5-5"/>"#,
        IconName::Copy => {
            r#"<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#
        }
        IconName::FileText => {
            r#"<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/><path d="M10 9H8"/><path d="M16 13H8"/><path d="M16 17H8"/>"#
        }
        IconName::Sun => {
            r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/>"#
        }
        IconName::Moon => r#"<path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/>"#,
        IconName::RefreshCw => {
            r#"<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>"#
        }
        IconName::Clock => {
            r#"<circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/>"#
        }
        IconName::AlarmClock => {
            r#"<circle cx="12" cy="13" r="8"/><path d="M12 9v4l2 2"/><path d="M5 3 2 6"/><path d="m22 6-3-3"/><path d="M6.38 18.7 4 21"/><path d="M17.64 18.67 20 21"/>"#
        }
        IconName::Cloud => r#"<path d="M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9Z"/>"#,
        IconName::MapPin => {
            r#"<path d="M20 10c0 6-8 12-8 12s-8-6-8-12a8 8 0 0 1 16 0Z"/><circle cx="12" cy="10" r="3"/>"#
        }
        IconName::BrightnessLow => {
            r#"<circle cx="12" cy="12" r="3"/><path d="M12 5v1"/><path d="M12 18v1"/><path d="M5 12h1"/><path d="M18 12h1"/>"#
        }
        IconName::BrightnessHigh => {
            r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v3"/><path d="M12 19v3"/><path d="m4.93 4.93 2.12 2.12"/><path d="m16.95 16.95 2.12 2.12"/><path d="M2 12h3"/><path d="M19 12h3"/><path d="m6.34 17.66-2.12 2.12"/><path d="m19.07 4.93-2.12 2.12"/>"#
        }
        IconName::MoreHorizontal => {
            r#"<circle cx="12" cy="12" r="1.2" fill="currentColor"/><circle cx="19" cy="12" r="1.2" fill="currentColor"/><circle cx="5" cy="12" r="1.2" fill="currentColor"/>"#
        }
        IconName::Archive => {
            r#"<rect width="20" height="5" x="2" y="3" rx="1"/><path d="M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8"/><path d="M10 12h4"/>"#
        }
        IconName::Flag => {
            r#"<path d="M4 15s1-1 4-1 5 2 8 2 4-1 4-1V3s-1 1-4 1-5-2-8-2-4 1-4 1z"/><line x1="4" x2="4" y1="22" y2="15"/>"#
        }
        IconName::Bell => {
            r#"<path d="M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9"/><path d="M10.3 21a1.94 1.94 0 0 0 3.4 0"/>"#
        }
        IconName::Search => r#"<circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/>"#,
        IconName::Mail => {
            r#"<rect width="20" height="16" x="2" y="4" rx="2"/><path d="m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7"/>"#
        }
        IconName::Lock => {
            r#"<rect width="18" height="11" x="3" y="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>"#
        }
        IconName::X => r#"<path d="M18 6 6 18"/><path d="m6 6 12 12"/>"#,
        IconName::Plus => r#"<path d="M5 12h14"/><path d="M12 5v14"/>"#,
        IconName::Minus => r#"<path d="M5 12h14"/>"#,
        IconName::Share => {
            r#"<path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><polyline points="16 6 12 2 8 6"/><line x1="12" x2="12" y1="2" y2="15"/>"#
        }
        IconName::Download => {
            r#"<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" x2="12" y1="15" y2="3"/>"#
        }
        IconName::Folder => {
            r#"<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>"#
        }
        IconName::Trash => {
            r#"<path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/>"#
        }
        IconName::Sparkles => {
            r#"<path d="m12 3-1.9 5.8a2 2 0 0 1-1.3 1.3L3 12l5.8 1.9a2 2 0 0 1 1.3 1.3L12 21l1.9-5.8a2 2 0 0 1 1.3-1.3L21 12l-5.8-1.9a2 2 0 0 1-1.3-1.3Z"/>"#
        }
        IconName::Edit => r#"<path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z"/>"#,
        IconName::CopyPlus => {
            r#"<line x1="15" x2="15" y1="12" y2="18"/><line x1="12" x2="18" y1="15" y2="15"/><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#
        }
        IconName::Bookmark => r#"<path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z"/>"#,
        IconName::Eye => {
            r#"<path d="M2 12s3-7 10-7 10 7 10 7-3 7-10 7-10-7-10-7Z"/><circle cx="12" cy="12" r="3"/>"#
        }
        IconName::BellOff => {
            r#"<path d="M8.7 3A6 6 0 0 1 18 8a21.3 21.3 0 0 0 .6 5"/><path d="M17 17H3s3-2 3-9a4.67 4.67 0 0 1 .3-1.7"/><path d="M10.3 21a1.94 1.94 0 0 0 3.4 0"/><path d="m2 2 20 20"/>"#
        }
        IconName::Tag => {
            r#"<path d="M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z"/><circle cx="7.5" cy="7.5" r=".5" fill="currentColor"/>"#
        }
        IconName::Menu => {
            r#"<line x1="4" x2="20" y1="12" y2="12"/><line x1="4" x2="20" y1="6" y2="6"/><line x1="4" x2="20" y1="18" y2="18"/>"#
        }
    }
}

/// Builds a complete 24x24 SVG document string for [`IconName`].
pub fn stroke_svg_markup(name: IconName) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">{}</svg>"#,
        inner_paths(name),
    )
}
