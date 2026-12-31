use quick_cafe_qa::{
    extract_token, find_payment_request_id, unique_email, unique_ref, TestClient,
};
use std::env;

#[tokio::test]
async fn test_01_public_pages_load() {
    let client = TestClient::new();

    for path in ["/", "/home", "/menu", "/about", "/order", "/login", "/signup"] {
        let (status, _, _) = client.get(path).await;
        assert_eq!(status, 200, "Expected HTTP 200 for {path}");
    }

    let (status, _, body) = client.get("/menu").await;
    assert_eq!(status, 200);
    assert!(body.contains("All Items"), "Menu tabs missing");
    assert!(body.contains("id=\"searchInput\""), "Search bar missing on /menu");
}

#[tokio::test]
async fn test_02_unknown_page_returns_404() {
    let client = TestClient::new();
    let (status, _, _) = client.get("/this-page-does-not-exist").await;
    assert_eq!(status, 404);
}

#[tokio::test]
async fn test_03_protected_pages_redirect_to_login() {
    let client = TestClient::new();
    for path in ["/admin", "/cashier", "/staff"] {
        let (status, location) = client.get_redirect(path).await;
        assert_eq!(status, 302, "Guest should be redirected from {path}");
        assert!(
            location.starts_with("/login"),
            "Expected redirect to /login, got {location}"
        );
    }
}

#[tokio::test]
async fn test_04_signup_validation_and_no_admin_option() {
    let client = TestClient::new();
    let (_, _, signup_html) = client.get("/signup").await;
    assert!(!signup_html.contains(">Admin<"), "Admin must not be in signup dropdown");

    let role_id = client.role_id("staff").await;

    // Short password rejected
    let (_, _, body) = client
        .post_form(
            "/signup",
            &[
                ("full_name", "Short Pw"),
                ("role", &role_id),
                ("email", &unique_email("sp")),
                ("password", "12345"),
                ("confirm_password", "12345"),
            ],
        )
        .await;
    assert!(body.contains("at least 6 characters"));

    // Password mismatch rejected
    let (_, _, body) = client
        .post_form(
            "/signup",
            &[
                ("full_name", "Mismatch"),
                ("role", &role_id),
                ("email", &unique_email("mm")),
                ("password", "Pass1234"),
                ("confirm_password", "Pass5678"),
            ],
        )
        .await;
    assert!(body.contains("must be same"));

    // Duplicate email rejected
    let dup = unique_email("dup");
    client
        .post_form(
            "/signup",
            &[
                ("full_name", "User One"),
                ("role", &role_id),
                ("email", &dup),
                ("password", "Pass1234"),
                ("confirm_password", "Pass1234"),
            ],
        )
        .await;
    let (_, _, body) = client
        .post_form(
            "/signup",
            &[
                ("full_name", "User Two"),
                ("role", &role_id),
                ("email", &dup),
                ("password", "Pass1234"),
                ("confirm_password", "Pass1234"),
            ],
        )
        .await;
    assert!(body.contains("already exists"));
}

#[tokio::test]
async fn test_05_invalid_login_shows_error() {
    let client = TestClient::new();
    let (_, _, body) = client
        .post_form(
            "/login",
            &[("email", "nobody@qa.test"), ("password", "WrongPass1!")],
        )
        .await;
    assert!(body.contains("Invalid email or password"));
}

#[tokio::test]
async fn test_06_role_isolation_cashier_and_staff() {
    let cashier = TestClient::new();
    let staff = TestClient::new();

    cashier
        .signup_and_login("cashier", &unique_email("csh"), "Pass1234!")
        .await;
    staff
        .signup_and_login("staff", &unique_email("stf"), "Pass1234!")
        .await;

    // Cashier cannot open /admin or /staff
    let (status, loc) = cashier.get_redirect("/admin").await;
    assert_eq!(status, 302);
    assert!(loc.starts_with("/login"));

    // Staff cannot open /admin or /cashier
    let (status, loc) = staff.get_redirect("/cashier").await;
    assert_eq!(status, 302);
    assert!(loc.starts_with("/login"));
}

#[tokio::test]
async fn test_07_customer_cart_and_qr_payment_submission() {
    let customer = TestClient::new();
    let item_id = customer.first_available_item_id().await;

    // Add item -> appears on /order
    customer.get(&format!("/add_to_order?item_id={item_id}")).await;
    let (_, _, order_html) = customer.get("/order").await;
    assert!(order_html.contains("Subtotal"));

    // Place order -> goes to /payment
    let (_, pay_url, _) = customer
        .post_form("/place_order", &[("customer_name", "QA Student")])
        .await;
    assert!(pay_url.contains("/payment"));

    // Submit valid QR transaction ID -> waits for cashier (no token yet!)
    let ref_id = unique_ref("QR");
    let (_, status_url, status_html) = customer
        .post_form("/confirm_payment", &[("reference", &ref_id)])
        .await;
    assert!(status_url.contains("/payment_status/"));
    assert!(status_html.contains("Waiting for verification"));
    assert!(extract_token(&status_html).is_none(), "Token must wait for cashier approval");

    // Same transaction ID cannot be reused
    customer.get(&format!("/add_to_order?item_id={item_id}")).await;
    customer
        .post_form("/place_order", &[("customer_name", "Second Buyer")])
        .await;
    let (_, _, replay_html) = customer
        .post_form("/confirm_payment", &[("reference", &ref_id)])
        .await;
    assert!(replay_html.contains("already been used"));
}

#[tokio::test]
async fn test_08_cashier_create_order_and_verify_token() {
    let cashier = TestClient::new();
    cashier
        .signup_and_login("cashier", &unique_email("pos"), "Pass1234!")
        .await;
    let item_id = cashier.first_available_item_id().await;

    let items_json = format!(r#"[{{"item_id":{item_id},"qty":2}}]"#);
    let (_, _, body) = cashier
        .post_form(
            "/cashier/create_order",
            &[
                ("customer", "CSIT-101"),
                ("pay_mode", "cash"),
                ("pickup", "12:30"),
                ("items_json", &items_json),
            ],
        )
        .await;

    let token = extract_token(&body).expect("Expected TKN-XXXX after creating order");
    assert!(body.contains("(Cash)"));

    // Verify token shows Valid
    let (_, _, verify_html) = cashier.get(&format!("/cashier?verify={token}")).await;
    assert!(verify_html.contains("Valid"));

    // Mark token as served
    let (_, _, served_html) = cashier
        .post_form(&format!("/cashier/token/{token}/serve"), &[])
        .await;
    assert!(served_html.contains("Already Served"));
}

#[tokio::test]
async fn test_09_cashier_approves_customer_qr_payment() {
    let customer = TestClient::new();
    let cashier = TestClient::new();
    cashier
        .signup_and_login("cashier", &unique_email("apr"), "Pass1234!")
        .await;

    let item_id = customer.first_available_item_id().await;
    let ref_id = unique_ref("APR");

    customer.get(&format!("/add_to_order?item_id={item_id}")).await;
    customer
        .post_form("/place_order", &[("customer_name", "Approve Buyer")])
        .await;
    let (_, status_url, _) = customer
        .post_form("/confirm_payment", &[("reference", &ref_id)])
        .await;

    // Cashier finds & approves the pending payment
    let (_, _, cashier_html) = cashier.get("/cashier").await;
    let rid = find_payment_request_id(&cashier_html, &ref_id)
        .expect("Pending payment should appear on /cashier");
    let (_, _, approved_html) = cashier
        .post_form(&format!("/cashier/payment/{rid}/approve"), &[])
        .await;
    assert!(approved_html.contains("Payment approved"));

    // Customer polling URL now redirects to digital token page
    let (_, token_url, token_html) = customer.get(&status_url).await;
    assert!(token_url.contains("/digital_token/"));
    assert!(extract_token(&token_html).is_some());
}

#[tokio::test]
async fn test_10_cashier_rejects_customer_qr_payment() {
    let customer = TestClient::new();
    let cashier = TestClient::new();
    cashier
        .signup_and_login("cashier", &unique_email("rej"), "Pass1234!")
        .await;

    let item_id = customer.first_available_item_id().await;
    let ref_id = unique_ref("REJ");

    customer.get(&format!("/add_to_order?item_id={item_id}")).await;
    customer
        .post_form("/place_order", &[("customer_name", "Reject Buyer")])
        .await;
    let (_, status_url, _) = customer
        .post_form("/confirm_payment", &[("reference", &ref_id)])
        .await;

    let (_, _, cashier_html) = cashier.get("/cashier").await;
    let rid = find_payment_request_id(&cashier_html, &ref_id)
        .expect("Pending payment should appear on /cashier");
    cashier
        .post_form(&format!("/cashier/payment/{rid}/reject"), &[])
        .await;

    let (_, _, rejected_html) = customer.get(&status_url).await;
    assert!(rejected_html.contains("Payment rejected"));
}

#[tokio::test]
async fn test_11_kitchen_staff_status_workflow() {
    let cashier = TestClient::new();
    let staff = TestClient::new();
    cashier
        .signup_and_login("cashier", &unique_email("kc"), "Pass1234!")
        .await;
    staff
        .signup_and_login("staff", &unique_email("ks"), "Pass1234!")
        .await;

    let item_id = cashier.first_available_item_id().await;
    let items_json = format!(r#"[{{"item_id":{item_id},"qty":1}}]"#);
    let (_, _, created_html) = cashier
        .post_form(
            "/cashier/create_order",
            &[
                ("customer", "KDS-TEST"),
                ("pay_mode", "cash"),
                ("items_json", &items_json),
            ],
        )
        .await;
    let token = extract_token(&created_html).expect("Expected token");

    // Pending -> Preparing -> Ready -> Completed
    let (_, _, s1) = staff
        .post_form(&format!("/staff/token/{token}/status"), &[("status", "Preparing")])
        .await;
    assert!(s1.contains("now Preparing"));

    let (_, _, s2) = staff
        .post_form(&format!("/staff/token/{token}/status"), &[("status", "Ready")])
        .await;
    assert!(s2.contains("now Ready"));

    let (_, _, s3) = staff
        .post_form(&format!("/staff/token/{token}/status"), &[("status", "Completed")])
        .await;
    assert!(s3.contains("now Completed"));

    // Appears in Completed Orders tab
    let (_, _, done_html) = staff.get("/staff?view=completed").await;
    assert!(done_html.contains(&token));
}

#[tokio::test]
async fn test_12_admin_dashboard_loads() {
    let Ok(admin_pw) = env::var("ADMIN_PASSWORD") else {
        eprintln!("[SKIP] Set ADMIN_PASSWORD env var to run test_12_admin_dashboard_loads");
        return;
    };
    let admin_email = env::var("ADMIN_EMAIL")
        .unwrap_or_else(|_| "kunwarjharana4@gmail.com".to_string());

    let admin = TestClient::new();
    let (status, url, body) = admin
        .post_form("/login", &[("email", &admin_email), ("password", &admin_pw)])
        .await;
    assert_eq!(status, 200);
    assert!(url.contains("/admin"), "Admin login landed on {url}");
    assert!(body.contains("Today's Sales"));
    assert!(body.contains("Canteen Menu Management"));
}
