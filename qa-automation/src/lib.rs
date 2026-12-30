use reqwest::{redirect::Policy, Client};
use scraper::{Html, Selector};
use std::env;
use std::sync::Arc;
use uuid::Uuid;

/// A simple HTTP test client that keeps cookies like a real browser tab.
pub struct TestClient {
    pub base_url: String,
    client: Client,
    no_redirect: Client,
}

impl TestClient {
    pub fn new() -> Self {
        let base_url = env::var("BASE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:5000".to_string())
            .trim_end_matches('/')
            .to_string();

        let jar = Arc::new(reqwest::cookie::Jar::default());

        let client = Client::builder()
            .cookie_provider(Arc::clone(&jar))
            .build()
            .expect("failed to build HTTP client");

        let no_redirect = Client::builder()
            .cookie_provider(jar)
            .redirect(Policy::none())
            .build()
            .expect("failed to build no-redirect HTTP client");

        Self {
            base_url,
            client,
            no_redirect,
        }
    }

    pub fn url(&self, path: &str) -> String {
        if path.starts_with("http://") || path.starts_with("https://") {
            path.to_string()
        } else {
            format!("{}{}", self.base_url, path)
        }
    }

    /// GET request (follows redirects). Returns (status_code, final_url, body).
    pub async fn get(&self, path: &str) -> (u16, String, String) {
        let resp = self
            .client
            .get(self.url(path))
            .send()
            .await
            .expect("GET request failed — is Flask running?");
        let status = resp.status().as_u16();
        let final_url = resp.url().to_string();
        let body = resp.text().await.unwrap_or_default();
        (status, final_url, body)
    }

    /// GET request without following redirects. Returns (status_code, Location header).
    pub async fn get_redirect(&self, path: &str) -> (u16, String) {
        let resp = self
            .no_redirect
            .get(self.url(path))
            .send()
            .await
            .expect("GET request failed — is Flask running?");
        let status = resp.status().as_u16();
        let location = resp
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        (status, location)
    }

    /// POST form data (follows redirects). Returns (status_code, final_url, body).
    pub async fn post_form(&self, path: &str, form: &[(&str, &str)]) -> (u16, String, String) {
        let resp = self
            .client
            .post(self.url(path))
            .form(form)
            .send()
            .await
            .expect("POST request failed — is Flask running?");
        let status = resp.status().as_u16();
        let final_url = resp.url().to_string();
        let body = resp.text().await.unwrap_or_default();
        (status, final_url, body)
    }

    /// Finds a role_id by name (e.g. "Cashier" or "Staff") from /signup.
    pub async fn role_id(&self, role_name: &str) -> String {
        let (_, _, body) = self.get("/signup").await;
        let doc = Html::parse_document(&body);
        let sel = Selector::parse("select[name='role'] option").unwrap();
        for opt in doc.select(&sel) {
            let text = opt.text().collect::<String>();
            if text.trim().eq_ignore_ascii_case(role_name) {
                if let Some(val) = opt.value().attr("value") {
                    return val.to_string();
                }
            }
        }
        panic!("Role '{role_name}' not found on /signup");
    }

    /// Creates a new user account and logs in.
    pub async fn signup_and_login(&self, role_name: &str, email: &str, password: &str) {
        let role_id = self.role_id(role_name).await;
        self.post_form(
            "/signup",
            &[
                ("full_name", "QA User"),
                ("role", &role_id),
                ("email", email),
                ("password", password),
                ("confirm_password", password),
            ],
        )
        .await;
        let (_, url, _) = self
            .post_form("/login", &[("email", email), ("password", password)])
            .await;
        assert!(
            url.contains(&format!("/{}", role_name.to_lowercase())),
            "Login failed for {role_name}, landed on {url}"
        );
    }

    /// Finds the first available menu item ID from /menu.
    pub async fn first_available_item_id(&self) -> String {
        let (_, _, body) = self.get("/menu").await;
        let doc = Html::parse_document(&body);
        let sel = Selector::parse("#pills-all a[href*='/add_to_order?item_id=']").unwrap();
        let href = doc
            .select(&sel)
            .next()
            .and_then(|a| a.value().attr("href"))
            .expect("No available menu item found on /menu");
        href.split("item_id=")
            .nth(1)
            .unwrap()
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect()
    }
}

/// Unique email <= 30 chars (matches `User.email = db.String(30)` in run.py).
pub fn unique_email(prefix: &str) -> String {
    let short = &Uuid::new_v4().simple().to_string()[..6];
    format!("{prefix}_{short}@qa.test").to_lowercase()
}

/// Unique payment reference ID (e.g. QR-A1B2C3D4).
pub fn unique_ref(prefix: &str) -> String {
    let short = &Uuid::new_v4().simple().to_string()[..8];
    format!("{prefix}-{short}").to_uppercase()
}

/// Extracts the first token number like `TKN-1234` from a page body.
pub fn extract_token(text: &str) -> Option<String> {
    let idx = text.find("TKN-")?;
    let digits: String = text[idx + 4..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.len() >= 4 {
        Some(format!("TKN-{digits}"))
    } else {
        None
    }
}

/// Finds the payment request ID belonging to a transaction reference on /cashier.
pub fn find_payment_request_id(cashier_html: &str, reference: &str) -> Option<String> {
    let ref_pos = cashier_html.find(reference)?;
    let after = &cashier_html[ref_pos..];
    let marker = "/cashier/payment/";
    let start = after.find(marker)? + marker.len();
    let id: String = after[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if id.is_empty() { None } else { Some(id) }
}
