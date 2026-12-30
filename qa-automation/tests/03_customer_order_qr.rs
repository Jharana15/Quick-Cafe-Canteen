use quick_cafe_qa::client::CafeClient;
use quick_cafe_qa::config::TestConfig;
use quick_cafe_qa::fixtures;
use quick_cafe_qa::parsers;
use quick_cafe_qa::selectors::routes;

#[tokio::test]
async fn customer_cart_add_update_remove_and_place_order() {
    let client = CafeClient::new(TestConfig::from_env()).unwrap();
    let menu = client.get(routes::MENU).await.unwrap();
    let items = parsers::parse_menu_cards(&menu.body);
    let target = items
        .into_iter()
        .find(|i| i.is_available && i.item_id.is_some())
        .expect("need at least one available menu item");
    let item_id = target.item_id.unwrap();

    // Add item twice -> quantity 2
    client
        .get(&format!("{}?item_id={item_id}", routes::ADD_TO_ORDER))
        .await
        .unwrap();
    client
        .get(&format!("{}?item_id={item_id}", routes::ADD_TO_ORDER))
        .await
        .unwrap();

    let order_page = client.get(routes::ORDER).await.unwrap();
    assert!(order_page.body.contains("× 2"), "expected quantity × 2 on /order");

    // Decrement by 1
    let encoded_name = url::form_urlencoded::byte_serialize(target.name.as_bytes()).collect::<String>();
    client
        .get(&format!("{}?item_name={encoded_name}&change=-1", routes::UPDATE_ORDER))
        .await
        .unwrap();
    let order_after_dec = client.get(routes::ORDER).await.unwrap();
    assert!(order_after_dec.body.contains("× 1"), "expected quantity × 1 after decrement");

    // Decrement to 0 -> item removed
    client
        .get(&format!("{}?item_name={encoded_name}&change=-1", routes::UPDATE_ORDER))
        .await
        .unwrap();
    let order_empty = client.get(routes::ORDER).await.unwrap();
    assert!(order_empty.body.contains("Your order list is empty."));

    // Placing an empty order must fail gracefully
    let empty_place = client
        .post_form(routes::PLACE_ORDER, &[("customer_name", "Empty Buyer")])
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&empty_place.body, "empty"));
}

#[tokio::test]
async fn qr_payment_submission_validation_and_duplicate_reference_protection() {
    let config = TestConfig::from_env();
    let customer_a = CafeClient::new(config.clone()).unwrap();
    let customer_b = CafeClient::new(config).unwrap();

    let menu = customer_a.get(routes::MENU).await.unwrap();
    let item = parsers::parse_menu_cards(&menu.body)
        .into_iter()
        .find(|i| i.is_available && i.item_id.is_some())
        .expect("need at least one available menu item");
    let item_id = item.item_id.unwrap();

    // Prepare Customer A cart & proceed to /payment
    customer_a
        .get(&format!("{}?item_id={item_id}", routes::ADD_TO_ORDER))
        .await
        .unwrap();
    let pay_a = customer_a
        .post_form(routes::PLACE_ORDER, &[("customer_name", "QA QR Buyer A")])
        .await
        .unwrap();
    assert!(pay_a.final_url.contains(routes::PAYMENT));
    assert!(pay_a.body.contains("QA QR Buyer A"));

    // Invalid reference IDs rejected (< 4 chars, invalid characters)
    for bad_ref in ["ab", "bad@ref!", ""] {
        let bad = customer_a
            .post_form(routes::CONFIRM_PAYMENT, &[("reference", bad_ref)])
            .await
            .unwrap();
        assert!(
            bad.final_url.contains(routes::PAYMENT),
            "expected redirect back to /payment for bad reference '{bad_ref}'"
        );
        assert!(parsers::has_flash_containing(&bad.body, "transaction / reference ID"));
    }

    // Valid reference ID creates Pending PaymentRequest (NO token issued yet!)
    let valid_ref = fixtures::unique_reference("QR");
    let status_page = customer_a
        .post_form(routes::CONFIRM_PAYMENT, &[("reference", &valid_ref)])
        .await
        .unwrap();
    assert!(
        status_page.final_url.contains(routes::PAYMENT_STATUS_PREFIX),
        "expected redirect to /payment_status/<public_id>, got {}",
        status_page.final_url
    );
    assert!(status_page.body.contains("Waiting for verification"));
    assert!(status_page.body.contains(&valid_ref));
    assert!(
        parsers::extract_token_number(&status_page.body).is_none(),
        "SECURITY BUG: token must NOT be generated before cashier verification!"
    );

    // Cart should be cleared after submitting payment
    let cart_after = customer_a.get(routes::ORDER).await.unwrap();
    assert!(cart_after.body.contains("Your order list is empty."));

    // Customer B attempts to replay the exact same transaction ID (case-insensitive)
    customer_b
        .get(&format!("{}?item_id={item_id}", routes::ADD_TO_ORDER))
        .await
        .unwrap();
    customer_b
        .post_form(routes::PLACE_ORDER, &[("customer_name", "QA QR Buyer B")])
        .await
        .unwrap();
    let replay = customer_b
        .post_form(routes::CONFIRM_PAYMENT, &[("reference", &valid_ref.to_lowercase())])
        .await
        .unwrap();
    assert!(
        parsers::has_flash_containing(&replay.body, "already been used"),
        "expected duplicate reference rejection, got {:?}",
        parsers::extract_flash_messages(&replay.body)
    );
}

#[tokio::test]
async fn unavailable_or_nonexistent_item_cannot_be_added() {
    let client = CafeClient::new(TestConfig::from_env()).unwrap();
    let resp = client.get("/add_to_order?item_id=999999").await.unwrap();
    assert!(parsers::has_flash_containing(&resp.body, "not available"));
}
