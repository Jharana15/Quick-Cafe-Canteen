use base64::Engine;
use hmac::{Hmac, Mac};
use serde_json::json;
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Signs an eSewa ePay v2 message using HMAC-SHA256 + standard Base64,
/// matching `esewa_sign()` in `run.py`.
pub fn sign(secret: &str, message: &str) -> String {
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts keys of any length");
    mac.update(message.as_bytes());
    base64::engine::general_purpose::STANDARD.encode(mac.finalize().into_bytes())
}

/// Builds a Base64-encoded JSON callback payload for `/esewa/success?data=...`.
pub fn build_callback_data(
    secret: &str,
    product_code: &str,
    transaction_uuid: &str,
    total_amount: &str,
    status: &str,
    transaction_code: &str,
) -> String {
    let signed_field_names = "transaction_code,status,total_amount,transaction_uuid,product_code";
    let message = format!(
        "transaction_code={transaction_code},status={status},total_amount={total_amount},transaction_uuid={transaction_uuid},product_code={product_code}"
    );
    let signature = sign(secret, &message);

    let payload = json!({
        "transaction_code": transaction_code,
        "status": status,
        "total_amount": total_amount,
        "transaction_uuid": transaction_uuid,
        "product_code": product_code,
        "signed_field_names": signed_field_names,
        "signature": signature,
    });

    base64::engine::general_purpose::STANDARD.encode(payload.to_string().as_bytes())
}

/// Encodes an arbitrary JSON value to Base64 for tamper / malformed-payload tests.
pub fn encode_json(value: &serde_json::Value) -> String {
    base64::engine::general_purpose::STANDARD.encode(value.to_string().as_bytes())
}
