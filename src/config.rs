use serde::Deserialize;
use config::Config as ConfigLoader;

#[derive(Deserialize)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

pub fn get_config() -> Config {
    let settings = ConfigLoader::builder()
        .add_source(config::File::with_name("config.yml"))
        .build()
        .expect("Failed to load configuration");

    let config: Config = settings
        .try_deserialize()
        .expect("Failed to deserialize configuration");

    return config;
}