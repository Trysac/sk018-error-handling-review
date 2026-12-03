#[derive(Debug)]
pub enum ConfigError {
    Io,
}

pub fn load_config() -> Result<String, ConfigError> {
    Ok(String::new())
}
