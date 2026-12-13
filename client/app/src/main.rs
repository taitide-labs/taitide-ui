//! Desktop entry point for macOS and Windows native runners.

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn main() -> impl std::process::Termination {
    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<nsh_app_taitide_ui::App>()),
        platform::AppOptions {
            title: "Liquid Glass UI".to_owned(),
            #[cfg(target_os = "windows")]
            app_id: "com.taitidelabs.taitideui".to_owned(),
            size: (1440, 900),
            ..Default::default()
        },
    )
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn main() {}
