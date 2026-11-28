#![cfg_attr(
    all(target_os = "windows", feature = "gui"),
    windows_subsystem = "windows"
)]

#[cfg(feature = "gui")]
fn main() -> eframe::Result<()> {
    vietkey_ai::gui::run()
}

#[cfg(not(feature = "gui"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use vietkey_ai::system::Config;

    let _config = Config::load_default()?;
    Ok(())
}
