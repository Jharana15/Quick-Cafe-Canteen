use quick_cafe_qa::client::CafeClient;
use quick_cafe_qa::config::TestConfig;
use quick_cafe_qa::esewa;
use quick_cafe_qa::parsers;
use quick_cafe_qa::selectors::routes;
use serde_json::json;

#[tokio::test]
async fn esewa_success_rejects_malformed_unsigned_and_tampered_callbacks() {
    let config = TestConfig::from_env();
    let client = CafeClient::new(config.clone()).unwrap();

    // 1. Malformed Base64
    let r1 = client
        .get(&format!("{}?data=!!!not_base64!!!", routes::ESEWA_SUCCESS))
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&r1.body, "Invalid payment response"));

    // 2. Valid JSON, forged signature
    let forged = esewa::encode_json(&json!({
        "transaction_code": "FAKE123",
        "status": "COMPLETE",
        "total_amount": "100",
        "transaction_uuid": "QCdeadbeef01",
        "product_code": config.esewa_product_code,
        "signed_field_names": "total_amount,transaction_uuid,product_code,status",
        "signature": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="
    }));
    let r2 = client
        .get(&format!("{}?data={forged}", routes::ESEWA_SUCCESS))
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&r2.body, "bad signature"));

    // 3. Valid HMAC signature, but missing required signed field (`status` omitted)
    let partial_msg = format!("total_amount=100,transaction_uuid=QC0001,product_code={}", config.esewa_product_code);
    let partial = esewa::encode_json(&json!({
        "status": "COMPLETE",
        "total_amount": "100",
        "transaction_uuid": "QC0001",
        "product_code": config.esewa_product_code,
        "signed_field_names": "total_amount,transaction_uuid,product_code",
        "signature": esewa::sign(&config.esewa_secret, &partial_msg)
    }));
    let r3 = client
        .get(&format!("{}?data={partial}", routes::ESEWA_SUCCESS))
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&r3.body, "bad signature"));

    // 4. Valid HMAC signature, unknown transaction_uuid
    let unknown_txn = esewa::build_callback_data(
        &config.esewa_secret,
        &config.esewa_product_code,
        "QC000000000000",
        "100",
        "COMPLETE",
        "ESW999",
    );
    let r4 = client
        .get(&format!("{}?data={unknown_txn}", routes::ESEWA_SUCCESS))
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&r4.body, "not completed"));

    // 5. Valid HMAC signature, wrong product_code
    let wrong_pc = esewa::build_callback_data(
        &config.esewa_secret,
        "WRONG_MERCHANT",
        "QC000000000000",
        "100",
        "COMPLETE",
        "ESW999",
    );
    let r5 = client
        .get(&format!("{}?data={wrong_pc}", routes::ESEWA_SUCCESS))
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&r5.body, "not completed"));
}

#[tokio::test]
async fn login_blocks_external_open_redirects() {
    let client = CafeClient::new(TestConfig::from_env()).unwrap();
    let role_id = client.role_id_by_name("staff").await.unwrap();
    let email = quick_cafe_qa::fixtures::unique_email("redir");
    client
        .signup("Redirect QA", &role_id, &email, "RedirPass1!", "RedirPass1!")
        .await
        .unwrap();

    for evil_next in ["https://evil.example", "//evil.example/phish", "http://127.0.0.1:9999"] {
        let resp = client
            .login_no_redirect(&email, "RedirPass1!", Some(evil_next))
            .await
            .unwrap();
        assert_eq!(resp.status, 302);
        let loc = resp.location_path().unwrap_or("");
        assert!(
            loc.starts_with(routes::STAFF),
            "OPEN REDIRECT VULNERABILITY for next={evil_next}: redirected to {loc}"
        );
    }
}

#[tokio::test]
async fn xss_and_sqli_payloads_do_not_execute_or_error_500() {
    let client = CafeClient::new(TestConfig::from_env()).unwrap();

    // SQLi attempt in login form
    let sqli = client
        .login("' OR '1'='1' --", "' OR '1'='1")
        .await
        .unwrap();
    assert_eq!(sqli.status, 200);
    assert!(parsers::has_flash_containing(&sqli.body, "Invalid email or password"));

    // XSS payload in customer_name should be HTML-escaped by Jinja2 autoescape
    let menu = client.get(routes::MENU).await.unwrap();
    let item = parsers::parse_menu_cards(&menu.body)
        .into_iter()
        .find(|i| i.is_available && i.item_id.is_some())
        .expect("need an available item");
    client
        .get(&format!("{}?item_id={}", routes::ADD_TO_ORDER, item.item_id.unwrap()))
        .await
        .unwrap();
    let xss = "<script>alert('xss')</script>";
    let pay = client
        .post_form(routes::PLACE_ORDER, &[("customer_name", xss)])
        .await
        .unwrap();
    assert_eq!(pay.status, 200);
    assert!(
        !pay.body.contains(xss),
        "CRITICAL XSS: unescaped <script> tag rendered in /payment!"
    );
    assert!(pay.body.contains("&lt;script&gt;"));

    // SQLi attempt in token verification lookup (unauthenticated route)
    let tok_sqli = client
        .get("/digital_token/'%20OR%201=1--")
        .await
        .unwrap();
    assert_eq!(tok_sqli.status, 200);
    assert!(parsers::has_flash_containing(&tok_sqli.body, "Token not found"));
}

#[tokio::test]
async fn security_audit_csrf_and_esewa_template_presence() {
    let config = TestConfig::from_env();
    let client = CafeClient::new(config.clone()).unwrap();

    let login_page = client.get(routes::LOGIN).await.unwrap();
    let has_csrf = parsers::has_csrf_input(&login_page.body);
    if config.strict_known_bugs {
        assert!(has_csrf, "DEF-004 STILL OPEN: state-changing POST forms lack CSRF tokens");
    } else if !has_csrf {
        eprintln!("[KNOWN DEFECT DEF-004] No CSRF token found on /login form (applies app-wide).");
    }

    // Verify /esewa/start fails cleanly if template `esewa_redirect.html` is missing
    let menu = client.get(routes::MENU).await.unwrap();
    let item = parsers::parse_menu_cards(&menu.body)
        .into_iter()
        .find(|i| i.is_available && i.item_id.is_some())
        .expect("need an available item");
    client
        .get(&format!("{}?item_id={}", routes::ADD_TO_ORDER, item.item_id.unwrap()))
        .await
        .unwrap();
    client
        .post_form(routes::PLACE_ORDER, &[("customer_name", "eSewa Audit")])
        .await
        .unwrap();
    let start = client.post_form(routes::ESEWA_START, &[]).await.unwrap();
    if config.strict_known_bugs {
        assert_eq!(
            start.status, 200,
            "DEF-002 STILL OPEN: /esewa/start returned {} (missing templates/esewa_redirect.html)",
            start.status
        );
    } else if start.status == 500 {
        eprintln!("[KNOWN DEFECT DEF-002] /esewa/start returned HTTP 500 (missing templates/esewa_redirect.html).");
    }
}
