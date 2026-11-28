use vietkey_ai::system::Config;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _config = Config::load_default()?;
    Ok(())
}
