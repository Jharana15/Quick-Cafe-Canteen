use base64::Engine;
use uuid::Uuid;

/// Generates a guaranteed unique email strictly <= 30 characters
/// (matching `User.email = db.String(30)` in `run.py`).
pub fn unique_email(prefix: &str) -> String {
    let id = Uuid::new_v4().simple().to_string();
    let short_id = &id[..8];
    let domain = "@qa.test"; // 8 chars
    let max_prefix = 30 - domain.len() - short_id.len() - 1; // 13 chars max
    let safe_prefix: String = prefix
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(max_prefix)
        .collect();
    let email = format!("{safe_prefix}_{short_id}{domain}").to_lowercase();
    debug_assert!(email.len() <= 30, "generated email exceeded 30 chars: {email}");
    email
}

/// Generates a unique valid payment reference ID (alphanumeric, 12 chars).
pub fn unique_reference(prefix: &str) -> String {
    let id = Uuid::new_v4().simple().to_string();
    format!("{prefix}-{}", &id[..10]).to_uppercase()
}

/// Generates a unique readable customer or menu item label.
pub fn unique_label(prefix: &str) -> String {
    let id = Uuid::new_v4().simple().to_string();
    format!("{prefix}-{}", &id[..6]).to_uppercase()
}

/// Minimal valid 1x1 transparent PNG bytes for multipart menu photo upload tests.
pub fn tiny_png_bytes() -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==")
        .expect("valid static PNG base64")
}
