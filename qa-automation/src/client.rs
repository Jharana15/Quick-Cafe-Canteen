use anyhow::{Context, Result};
use reqwest::header::LOCATION;
use reqwest::multipart::{Form as MultipartForm, Part};
use reqwest::redirect::Policy;
use reqwest::{Client, Response};
use std::collections::HashMap;
use std::sync::Arc;

use crate::config::TestConfig;
use crate::models::RawHttpResponse;
use crate::parsers;
use crate::selectors::routes;

/// Cookie-isolated HTTP test client representing one user/browser session.
/// Maintains two internal reqwest clients sharing the exact same cookie jar:
/// - `follow`: follows redirects automatically (like a browser)
/// - `no_redirect`: stops at 301/302/303 so tests can inspect `Location` headers & RBAC
#[derive(Clone)]
pub struct CafeClient {
    config: TestConfig,
    follow: Client,
    no_redirect: Client,
}

impl CafeClient {
    pub fn new(config: TestConfig) -> Result<Self> {
        let jar = Arc::new(reqwest::cookie::Jar::default());

        let follow = Client::builder()
            .cookie_provider(Arc::clone(&jar))
            .timeout(config.request_timeout)
            .redirect(Policy::limited(10))
            .build()
            .context("failed to build follow-redirect HTTP client")?;

        let no_redirect = Client::builder()
            .cookie_provider(jar)
            .timeout(config.request_timeout)
            .redirect(Policy::none())
            .build()
            .context("failed to build no-redirect HTTP client")?;

        Ok(Self {
            config,
            follow,
            no_redirect,
        })
    }

    pub fn config(&self) -> &TestConfig {
        &self.config
    }

    pub async fn get(&self, path: &str) -> Result<RawHttpResponse> {
        let url = self.config.url(path);
        let resp = self
            .follow
            .get(&url)
            .send()
            .await
            .with_context(|| format!("GET {url} failed"))?;
        Self::to_raw(resp).await
    }

    pub async fn get_no_redirect(&self, path: &str) -> Result<RawHttpResponse> {
        let url = self.config.url(path);
        let resp = self
            .no_redirect
            .get(&url)
            .send()
            .await
            .with_context(|| format!("GET (no-redirect) {url} failed"))?;
        Self::to_raw(resp).await
    }

    pub async fn get_with_referer(&self, path: &str, referer: &str) -> Result<RawHttpResponse> {
        let url = self.config.url(path);
        let resp = self
            .no_redirect
            .get(&url)
            .header("Referer", self.config.url(referer))
            .send()
            .await
            .with_context(|| format!("GET {url} with Referer failed"))?;
        Self::to_raw(resp).await
    }

    pub async fn post_form(
        &self,
        path: &str,
        params: &[(&str, &str)],
    ) -> Result<RawHttpResponse> {
        let url = self.config.url(path);
        let resp = self
            .follow
            .post(&url)
            .form(params)
            .send()
            .await
            .with_context(|| format!("POST {url} failed"))?;
        Self::to_raw(resp).await
    }

    pub async fn post_form_no_redirect(
        &self,
        path: &str,
        params: &[(&str, &str)],
    ) -> Result<RawHttpResponse> {
        let url = self.config.url(path);
        let resp = self
            .no_redirect
            .post(&url)
            .form(params)
            .send()
            .await
            .with_context(|| format!("POST (no-redirect) {url} failed"))?;
        Self::to_raw(resp).await
    }

    pub async fn post_multipart_no_redirect(
        &self,
        path: &str,
        text_fields: HashMap<String, String>,
        file_field: Option<(&str, &str, &str, Vec<u8>)>,
    ) -> Result<RawHttpResponse> {
        let url = self.config.url(path);
        let mut form = MultipartForm::new();
        for (k, v) in text_fields {
            form = form.text(k, v);
        }
        if let Some((field_name, filename, mime, bytes)) = file_field {
            let part = Part::bytes(bytes)
                .file_name(filename.to_string())
                .mime_str(mime)
                .context("invalid mime type for upload")?;
            form = form.part(field_name.to_string(), part);
        }
        let resp = self
            .no_redirect
            .post(&url)
            .multipart(form)
            .send()
            .await
            .with_context(|| format!("POST multipart {url} failed"))?;
        Self::to_raw(resp).await
    }

    pub async fn post_multipart(
        &self,
        path: &str,
        text_fields: HashMap<String, String>,
        file_field: Option<(&str, &str, &str, Vec<u8>)>,
    ) -> Result<RawHttpResponse> {
        let url = self.config.url(path);
        let mut form = MultipartForm::new();
        for (k, v) in text_fields {
            form = form.text(k, v);
        }
        if let Some((field_name, filename, mime, bytes)) = file_field {
            let part = Part::bytes(bytes)
                .file_name(filename.to_string())
                .mime_str(mime)
                .context("invalid mime type for upload")?;
            form = form.part(field_name.to_string(), part);
        }
        let resp = self
            .follow
            .post(&url)
            .multipart(form)
            .send()
            .await
            .with_context(|| format!("POST multipart {url} failed"))?;
        Self::to_raw(resp).await
    }

    // ---- High-level reusable domain helpers ----

    /// Registers a new user via `/signup` and returns the raw response.
    pub async fn signup(
        &self,
        full_name: &str,
        role_id: &str,
        email: &str,
        password: &str,
        confirm_password: &str,
    ) -> Result<RawHttpResponse> {
        self.post_form(
            routes::SIGNUP,
            &[
                ("full_name", full_name),
                ("role", role_id),
                ("email", email),
                ("password", password),
                ("confirm_password", confirm_password),
            ],
        )
        .await
    }

    /// Logs in via `/login` without following the redirect so callers can verify exact redirect target.
    pub async fn login_no_redirect(
        &self,
        email: &str,
        password: &str,
        next: Option<&str>,
    ) -> Result<RawHttpResponse> {
        let mut form = vec![("email", email), ("password", password)];
        if let Some(n) = next {
            form.push(("next", n));
        }
        self.post_form_no_redirect(routes::LOGIN, &form).await
    }

    /// Logs in via `/login` and follows redirects to the destination dashboard.
    pub async fn login(&self, email: &str, password: &str) -> Result<RawHttpResponse> {
        self.post_form(
            routes::LOGIN,
            &[("email", email), ("password", password)],
        )
        .await
    }

    pub async fn logout(&self) -> Result<RawHttpResponse> {
        self.get_no_redirect(routes::LOGOUT).await
    }

    /// Fetches `/signup` and looks up the `role_id` for a role name (case-insensitive, e.g. "cashier" or "staff").
    pub async fn role_id_by_name(&self, name: &str) -> Result<String> {
        let resp = self.get(routes::SIGNUP).await?;
        let roles = parsers::parse_signup_roles(&resp.body);
        roles
            .into_iter()
            .find(|r| r.name.eq_ignore_ascii_case(name))
            .map(|r| r.role_id)
            .with_context(|| format!("role '{name}' not found on /signup"))
    }

    /// Creates a brand new Cashier or Staff account and logs this client in as that user.
    pub async fn register_and_login_role(
        &self,
        role_name: &str,
        full_name: &str,
        email: &str,
        password: &str,
    ) -> Result<RawHttpResponse> {
        let role_id = self.role_id_by_name(role_name).await?;
        let signup_resp = self
            .signup(full_name, &role_id, email, password, password)
            .await?;
        anyhow::ensure!(
            signup_resp.status == 200
                && signup_resp.final_url.contains(routes::LOGIN),
            "expected signup to redirect to /login, got status={} url={} flashes={:?}",
            signup_resp.status,
            signup_resp.final_url,
            parsers::extract_flash_messages(&signup_resp.body)
        );
        self.login(email, password).await
    }

    /// Checks whether the target server is reachable.
    pub async fn is_server_up(&self) -> bool {
        self.get(routes::HOME)
            .await
            .map(|r| r.is_success())
            .unwrap_or(false)
    }

    async fn to_raw(resp: Response) -> Result<RawHttpResponse> {
        let status = resp.status().as_u16();
        let final_url = resp.url().to_string();
        let location = resp
            .headers()
            .get(LOCATION)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());
        let body = resp.text().await.unwrap_or_default();
        Ok(RawHttpResponse {
            status,
            final_url,
            location,
            body,
        })
    }
}
