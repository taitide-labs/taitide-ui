use nsh_core::platform::Os;
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, windowed_root};

use super::*;

#[component]
fn CheckboxHost() -> impl IntoElement {
    let remember = signal(true);
    view()
        .p_6()
        .gap_4()
        .child(
            glass_checkbox()
                .label("Remember this device")
                .checked(remember)
                .on_change(move |next| remember.set(next)),
        )
        .child(
            glass_checkbox()
                .label("Circle")
                .shape(CheckboxShape::Circle)
                .default_checked(false),
        )
        .child(text(move || {
            if remember.get() {
                "Remember: yes"
            } else {
                "Remember: no"
            }
        }))
}

#[test]
fn checkbox_renders_shapes_and_toggles_controlled_and_uncontrolled() {
    let mut config = EngineConfig::new(windowed_root::<CheckboxHost>());
    config.environment.os = Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    app.wait_for("Remember this device").unwrap();
    app.wait_for("Circle").unwrap();
    app.wait_for("Remember: yes").unwrap();

    app.press("Remember this device").unwrap();
    app.wait_for("Remember: no").unwrap();

    app.press_key("tab").unwrap();
    app.press_key("space").unwrap();
    app.wait_for("Remember: yes").unwrap();
}
