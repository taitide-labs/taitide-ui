use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

#[test]
fn app_mounts_docs_introduction() -> Result<(), String> {
    let mut app = Headless::start(EngineConfig::new(Root::of::<crate::App>()))
        .map_err(|err| err.to_string())?;
    app.wait_for("Liquid Glass UI")?;
    Ok(())
}
