use std::env;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct TestConfig {
    pub base_url: String,
    pub admin_email: String,
    pub admin_password: Option<String>,
    pub cashier_email: Option<String>,
    pub cashier_password: Option<String>,
    pub staff_email: Option<String>,
    pub staff_password: Option<String>,
    pub esewa_product_code: String,
    pub esewa_secret: String,
    pub request_timeout: Duration,
    pub test_db_path: Option<String>,
    pub webdriver_url: String,
    pub headless: bool,
    /// When `false` (default), tests that document confirmed open defects log warnings
    /// instead of blocking CI. Flip to `true` after fixes are merged to enforce regression.
    pub strict_known_bugs: bool,
    pub report_dir: String,
}

impl TestConfig {
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();

        let base_url = env::var("BASE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:5000".to_string())
            .trim_end_matches('/')
            .to_string();

        let admin_email = env::var("ADMIN_EMAIL")
            .unwrap_or_else(|_| "kunwarjharana4@gmail.com".to_string())
            .trim()
            .to_lowercase();

        let timeout_secs: u64 = env::var("REQUEST_TIMEOUT_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(15);

        Self {
            base_url,
            admin_email,
            admin_password: non_empty_env("ADMIN_PASSWORD"),
            cashier_email: non_empty_env("CASHIER_EMAIL"),
            cashier_password: non_empty_env("CASHIER_PASSWORD"),
            staff_email: non_empty_env("STAFF_EMAIL"),
            staff_password: non_empty_env("STAFF_PASSWORD"),
            esewa_product_code: env::var("ESEWA_PRODUCT_CODE")
                .unwrap_or_else(|_| "EPAYTEST".to_string()),
            esewa_secret: env::var("ESEWA_SECRET")
                .unwrap_or_else(|_| "8gBm/:&EnhH.1/q".to_string()),
            request_timeout: Duration::from_secs(timeout_secs),
            test_db_path: non_empty_env("TEST_DB_PATH"),
            webdriver_url: env::var("WEBDRIVER_URL")
                .unwrap_or_else(|_| "http://127.0.0.1:9515".to_string()),
            headless: env::var("HEADLESS")
                .map(|v| !matches!(v.to_lowercase().as_str(), "false" | "0" | "no"))
                .unwrap_or(true),
            strict_known_bugs: env::var("STRICT_KNOWN_BUGS")
                .map(|v| matches!(v.to_lowercase().as_str(), "true" | "1" | "yes"))
                .unwrap_or(false),
            report_dir: env::var("REPORT_DIR").unwrap_or_else(|_| "reports".to_string()),
        }
    }

    pub fn url(&self, path: &str) -> String {
        if path.starts_with("http://") || path.starts_with("https://") {
            path.to_string()
        } else if path.starts_with('/') {
            format!("{}{}", self.base_url, path)
        } else {
            format!("{}/{}", self.base_url, path)
        }
    }

    pub fn require_admin_password(&self) -> Option<(&str, &str)> {
        self.admin_password
            .as_deref()
            .map(|pw| (self.admin_email.as_str(), pw))
    }
}

fn non_empty_env(key: &str) -> Option<String> {
    env::var(key).ok().and_then(|v| {
        let trimmed = v.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}
