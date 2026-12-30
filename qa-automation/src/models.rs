use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlashMessage {
    pub category: Option<String>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MenuItemCard {
    pub item_id: Option<i64>,
    pub name: String,
    pub price: f64,
    pub is_available: bool,
    pub image_src: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleOption {
    pub role_id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdminMenuRow {
    pub item_id: i64,
    pub name: String,
    pub price: f64,
    pub is_available: bool,
    pub category: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdminUserRow {
    pub user_id: i64,
    pub name: String,
    pub email: String,
    pub role: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingPaymentView {
    pub request_id: i64,
    pub customer: String,
    pub reference: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KitchenCard {
    pub token_number: String,
    pub customer: String,
    pub status: String,
    pub next_status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashierOrderItem {
    pub item_id: i64,
    pub qty: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawHttpResponse {
    pub status: u16,
    pub final_url: String,
    pub location: Option<String>,
    pub body: String,
}

impl RawHttpResponse {
    pub fn is_redirect(&self) -> bool {
        (300..400).contains(&self.status)
    }

    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    pub fn location_path(&self) -> Option<&str> {
        self.location.as_deref()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmokeCheckResult {
    pub name: String,
    pub endpoint: String,
    pub status_code: u16,
    pub passed: bool,
    pub latency_ms: u128,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmokeReport {
    pub target_url: String,
    pub executed_at: String,
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub checks: Vec<SmokeCheckResult>,
}
