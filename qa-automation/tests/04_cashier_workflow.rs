use quick_cafe_qa::client::CafeClient;
use quick_cafe_qa::config::TestConfig;
use quick_cafe_qa::fixtures;
use quick_cafe_qa::parsers;
use quick_cafe_qa::selectors::routes;
use serde_json::json;

async fn setup_cashier(config: &TestConfig) -> CafeClient {
    let client = CafeClient::new(config.clone()).unwrap();
    let email = fixtures::unique_email("csh");
    let resp = client
        .register_and_login_role("cashier", "QA Cashier", &email, "CashPass1!")
        .await
        .unwrap();
    assert!(resp.final_url.contains(routes::CASHIER));
    client
}

async fn first_available_item(client: &CafeClient) -> (i64, String, f64) {
    let menu = client.get(routes::MENU).await.unwrap();
    let item = parsers::parse_menu_cards(&menu.body)
        .into_iter()
        .find(|i| i.is_available && i.item_id.is_some())
        .expect("need at least one available menu item");
    (item.item_id.unwrap(), item.name, item.price)
}

#[tokio::test]
async fn cashier_creates_cash_and_digital_orders_and_resists_price_tampering() {
    let config = TestConfig::from_env();
    let cashier = setup_cashier(&config).await;
    let (item_id, _name, db_price) = first_available_item(&cashier).await;

    // Attempt to tamper price=0.01 in items_json — backend must ignore it and use DB price
    let tampered_payload = json!([{ "item_id": item_id, "qty": 2, "price": 0.01 }]).to_string();
    let cust_cash = fixtures::unique_label("CSIT");
    let create_cash = cashier
        .post_form(
            routes::CASHIER_CREATE_ORDER,
            &[
                ("customer", &cust_cash),
                ("pay_mode", "cash"),
                ("pickup", "12:30"),
                ("items_json", &tampered_payload),
            ],
        )
        .await
        .unwrap();

    let expected_total = format!("{:.0}", db_price * 2.0);
    let flashes = parsers::extract_flash_messages(&create_cash.body);
    let token = parsers::extract_token_number(&format!("{flashes:?}"))
        .expect("expected issued TKN-XXXX token number in flash message");
    assert!(
        parsers::has_flash_containing(&create_cash.body, &expected_total),
        "SECURITY/PRICING BUG: expected server-computed total {expected_total}, flashes={flashes:?}"
    );
    assert!(parsers::has_flash_containing(&create_cash.body, "(Cash)"));

    // Verify token & mark as served
    let verify = cashier
        .get(&format!("{}?verify={token}", routes::CASHIER))
        .await
        .unwrap();
    assert!(verify.body.contains("Valid"));
    assert!(verify.body.contains(&cust_cash));

    let serve = cashier
        .post_form(&routes::cashier_serve_token(&token), &[])
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&serve.body, "marked as served"));
    assert!(serve.body.contains("Already Served"));

    // Create a Digital walk-in order
    let digital_payload = json!([{ "item_id": item_id, "qty": 1 }]).to_string();
    let create_dig = cashier
        .post_form(
            routes::CASHIER_CREATE_ORDER,
            &[
                ("customer", "DIG-102"),
                ("pay_mode", "digital"),
                ("pickup", ""),
                ("items_json", &digital_payload),
            ],
        )
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&create_dig.body, "(Digital)"));
}

#[tokio::test]
async fn cashier_order_validation_rejects_bad_inputs() {
    let config = TestConfig::from_env();
    let cashier = setup_cashier(&config).await;
    let (item_id, _, _) = first_available_item(&cashier).await;

    // Invalid quantity (0 and 51)
    for bad_qty in [0, 51, -3] {
        let payload = json!([{ "item_id": item_id, "qty": bad_qty }]).to_string();
        let r = cashier
            .post_form(
                routes::CASHIER_CREATE_ORDER,
                &[("customer", "QA"), ("pay_mode", "cash"), ("items_json", &payload)],
            )
            .await
            .unwrap();
        assert!(parsers::has_flash_containing(&r.body, "Invalid order data"));
    }

    // Empty cart
    let r = cashier
        .post_form(
            routes::CASHIER_CREATE_ORDER,
            &[("customer", "QA"), ("pay_mode", "cash"), ("items_json", "[]")],
        )
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&r.body, "at least one item"));

    // Unknown token lookup
    let miss = cashier.get("/cashier?verify=TKN-0000").await.unwrap();
    assert!(miss.body.contains("was not found"));
}

#[tokio::test]
async fn cashier_approves_and_rejects_customer_qr_payments_idempotently() {
    let config = TestConfig::from_env();
    let customer = CafeClient::new(config.clone()).unwrap();
    let cashier = setup_cashier(&config).await;
    let (item_id, _, _) = first_available_item(&customer).await;

    // --- Flow A: Approve ---
    let ref_approve = fixtures::unique_reference("APR");
    customer
        .get(&format!("{}?item_id={item_id}", routes::ADD_TO_ORDER))
        .await
        .unwrap();
    customer
        .post_form(routes::PLACE_ORDER, &[("customer_name", "QA Approve Buyer")])
        .await
        .unwrap();
    let status_resp = customer
        .post_form(routes::CONFIRM_PAYMENT, &[("reference", &ref_approve)])
        .await
        .unwrap();
    let status_url = status_resp.final_url.clone();

    let cashier_page = cashier.get(routes::CASHIER).await.unwrap();
    let pending = parsers::parse_pending_payments(&cashier_page.body);
    let apr_req = pending
        .iter()
        .find(|p| p.reference == ref_approve)
        .expect("pending payment for ref_approve not visible on /cashier");

    let approve_resp = cashier
        .post_form(&routes::cashier_approve_payment(apr_req.request_id), &[])
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&approve_resp.body, "Payment approved"));

    // Double-approve must be blocked
    let double_apr = cashier
        .post_form(&routes::cashier_approve_payment(apr_req.request_id), &[])
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&double_apr.body, "already handled"));

    // Customer's polling URL should now redirect to /digital_token/<TKN-XXXX>
    let customer_token = customer.get(&status_url).await.unwrap();
    assert!(
        customer_token.final_url.contains(routes::TOKEN_PREFIX),
        "expected approved status URL to redirect to digital token, got {}",
        customer_token.final_url
    );

    // --- Flow B: Reject ---
    let ref_reject = fixtures::unique_reference("REJ");
    customer
        .get(&format!("{}?item_id={item_id}", routes::ADD_TO_ORDER))
        .await
        .unwrap();
    customer
        .post_form(routes::PLACE_ORDER, &[("customer_name", "QA Reject Buyer")])
        .await
        .unwrap();
    let rej_status_resp = customer
        .post_form(routes::CONFIRM_PAYMENT, &[("reference", &ref_reject)])
        .await
        .unwrap();
    let rej_status_url = rej_status_resp.final_url.clone();

    let cashier_page2 = cashier.get(routes::CASHIER).await.unwrap();
    let rej_req = parsers::parse_pending_payments(&cashier_page2.body)
        .into_iter()
        .find(|p| p.reference == ref_reject)
        .expect("pending payment for ref_reject not visible on /cashier");

    let reject_resp = cashier
        .post_form(&routes::cashier_reject_payment(rej_req.request_id), &[])
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&reject_resp.body, "rejected"));

    // Customer sees "Payment rejected" and NO token
    let customer_rej = customer.get(&rej_status_url).await.unwrap();
    assert!(customer_rej.body.contains("Payment rejected"));
    assert!(parsers::extract_token_number(&customer_rej.body).is_none());
}
