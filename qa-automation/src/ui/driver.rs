use anyhow::{Context, Result};
use thirtyfour::prelude::*;

use crate::config::TestConfig;

/// Spawns a Chrome WebDriver session pointed at `WEBDRIVER_URL` (default `http://127.0.0.1:9515`).
pub async fn spawn_chrome(config: &TestConfig) -> Result<WebDriver> {
    let mut caps = DesiredCapabilities::chrome();
    if config.headless {
        caps.add_arg("--headless=new")?;
    }
    caps.add_arg("--no-sandbox")?;
    caps.add_arg("--disable-dev-shm-usage")?;
    caps.add_arg("--window-size=1440,900")?;

    let driver = WebDriver::new(&config.webdriver_url, caps)
        .await
        .with_context(|| {
            format!(
                "failed to connect to WebDriver at {} (start chromedriver first)",
                config.webdriver_url
            )
        })?;
    Ok(driver)
}
