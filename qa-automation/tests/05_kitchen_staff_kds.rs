use quick_cafe_qa::client::CafeClient;
use quick_cafe_qa::config::TestConfig;
use quick_cafe_qa::fixtures;
use quick_cafe_qa::parsers;
use quick_cafe_qa::selectors::routes;
use serde_json::json;

#[tokio::test]
async fn kitchen_kds_enforces_strict_pending_preparing_ready_completed_flow() {
    let config = TestConfig::from_env();
    let cashier = CafeClient::new(config.clone()).unwrap();
    let staff = CafeClient::new(config).unwrap();

    // Register fresh Cashier & Staff sessions
    cashier
        .register_and_login_role("cashier", "QA KDS Cashier", &fixtures::unique_email("kc"), "Pass1234!")
        .await
        .unwrap();
    staff
        .register_and_login_role("staff", "QA KDS Cook", &fixtures::unique_email("ks"), "Pass1234!")
        .await
        .unwrap();

    // Seed a new token via Cashier
    let menu = cashier.get(routes::MENU).await.unwrap();
    let item = parsers::parse_menu_cards(&menu.body)
        .into_iter()
        .find(|i| i.is_available && i.item_id.is_some())
        .expect("need an available item");

    let payload = json!([{ "item_id": item.item_id.unwrap(), "qty": 1 }]).to_string();
    let customer_label = fixtures::unique_label("KDS");
    let created = cashier
        .post_form(
            routes::CASHIER_CREATE_ORDER,
            &[
                ("customer", &customer_label),
                ("pay_mode", "cash"),
                ("pickup", "13:15"),
                ("items_json", &payload),
            ],
        )
        .await
        .unwrap();
    let token = parsers::extract_token_number(&format!(
        "{:?}",
        parsers::extract_flash_messages(&created.body)
    ))
    .expect("expected token number");

    // 1. Token appears on KDS active view as Pending
    let active_1 = staff.get(routes::STAFF).await.unwrap();
    let card_1 = parsers::parse_kitchen_cards(&active_1.body)
        .into_iter()
        .find(|c| c.token_number == token)
        .expect("newly issued token should appear on /staff");
    assert_eq!(card_1.status, "Pending");
    assert_eq!(card_1.next_status.as_deref(), Some("Preparing"));

    // 2. Illegal jump: Pending -> Completed must be rejected
    let bad_jump = staff
        .post_form(&routes::staff_update_status(&token), &[("status", "Completed")])
        .await
        .unwrap();
    assert!(
        parsers::has_flash_containing(&bad_jump.body, "already updated"),
        "expected illegal state transition rejection"
    );

    // 3. Pending -> Preparing
    let step_prep = staff
        .post_form(&routes::staff_update_status(&token), &[("status", "Preparing")])
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&step_prep.body, "now Preparing"));

    // 4. Preparing -> Ready
    let step_ready = staff
        .post_form(&routes::staff_update_status(&token), &[("status", "Ready")])
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&step_ready.body, "now Ready"));

    // 5. Ready -> Completed
    let step_done = staff
        .post_form(&routes::staff_update_status(&token), &[("status", "Completed")])
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&step_done.body, "now Completed"));

    // 6. Token no longer appears in Active view, appears in Completed view
    let active_end = staff.get(routes::STAFF).await.unwrap();
    assert!(
        !parsers::parse_kitchen_cards(&active_end.body)
            .iter()
            .any(|c| c.token_number == token),
        "completed token must leave Active Orders view"
    );

    let completed_view = staff.get("/staff?view=completed").await.unwrap();
    assert!(
        parsers::parse_kitchen_cards(&completed_view.body)
            .iter()
            .any(|c| c.token_number == token && c.status == "Completed"),
        "completed token should appear in /staff?view=completed"
    );

    // 7. Duplicate completion attempt rejected
    let repeat_done = staff
        .post_form(&routes::staff_update_status(&token), &[("status", "Completed")])
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&repeat_done.body, "already updated"));
}

#[tokio::test]
async fn kitchen_unknown_token_returns_flash_error() {
    let staff = CafeClient::new(TestConfig::from_env()).unwrap();
    staff
        .register_and_login_role("staff", "QA KDS Miss", &fixtures::unique_email("km"), "Pass1234!")
        .await
        .unwrap();

    let resp = staff
        .post_form(&routes::staff_update_status("TKN-0000"), &[("status", "Preparing")])
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&resp.body, "Token not found"));
}
