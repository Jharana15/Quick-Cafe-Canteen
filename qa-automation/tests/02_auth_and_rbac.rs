use quick_cafe_qa::client::CafeClient;
use quick_cafe_qa::config::TestConfig;
use quick_cafe_qa::fixtures;
use quick_cafe_qa::parsers;
use quick_cafe_qa::selectors::routes;

#[tokio::test]
async fn unauthenticated_users_are_redirected_from_protected_dashboards() {
    let client = CafeClient::new(TestConfig::from_env()).unwrap();

    for path in [routes::ADMIN, routes::CASHIER, routes::STAFF, routes::DASHBOARD] {
        let resp = client.get_no_redirect(path).await.unwrap();
        assert_eq!(resp.status, 302, "expected 302 for unauthenticated GET {path}");
        let loc = resp.location_path().unwrap_or("");
        assert!(loc.starts_with(routes::LOGIN), "expected redirect to /login from {path}, got {loc}");
    }

    // POST endpoints must also reject unauthenticated callers
    let post_endpoints = [
        routes::ADMIN_MENU_ADD,
        routes::CASHIER_CREATE_ORDER,
        "/staff/token/TKN-9999/status",
    ];
    for path in post_endpoints {
        let resp = client.post_form_no_redirect(path, &[("x", "1")]).await.unwrap();
        assert_eq!(resp.status, 302, "expected 302 for unauthenticated POST {path}");
        assert!(
            resp.location_path().unwrap_or("").starts_with(routes::LOGIN),
            "expected redirect to /login for POST {path}"
        );
    }
}

#[tokio::test]
async fn signup_never_exposes_or_accepts_admin_role() {
    let client = CafeClient::new(TestConfig::from_env()).unwrap();
    let page = client.get(routes::SIGNUP).await.unwrap();
    let roles = parsers::parse_signup_roles(&page.body);

    assert!(!roles.is_empty(), "expected Cashier/Staff roles on /signup");
    for r in &roles {
        assert_ne!(
            r.name.to_lowercase(),
            "admin",
            "SECURITY BUG: Admin role must never appear in public /signup dropdown"
        );
    }

    // Attempt privilege escalation by tampering with role_id values that might correspond to Admin
    for candidate_role_id in ["3", "4", "999", "admin"] {
        let email = fixtures::unique_email("priv");
        let resp = client
            .signup("Privilege Probe", candidate_role_id, &email, "ValidPass1!", "ValidPass1!")
            .await
            .unwrap();
        // Either rejected with "valid role" flash, or if role_id happened to be Cashier/Staff it wouldn't be admin.
        if !resp.final_url.contains(routes::LOGIN) {
            assert!(
                parsers::has_flash_containing(&resp.body, "valid role"),
                "unexpected response for tampered role_id={candidate_role_id}: {:?}",
                parsers::extract_flash_messages(&resp.body)
            );
        } else {
            // Confirm logging in does NOT grant /admin access
            let login = client.login(&email, "ValidPass1!").await.unwrap();
            assert!(
                !login.final_url.ends_with(routes::ADMIN),
                "CRITICAL: user signed up with role_id={candidate_role_id} landed on /admin!"
            );
        }
    }
}

#[tokio::test]
async fn signup_validation_rules_enforced() {
    let client = CafeClient::new(TestConfig::from_env()).unwrap();
    let staff_role = client.role_id_by_name("staff").await.unwrap();

    // 1. Short password (< 6)
    let r = client
        .signup("Short Pw", &staff_role, &fixtures::unique_email("sp"), "12345", "12345")
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&r.body, "at least 6 characters"));

    // 2. Password mismatch
    let r = client
        .signup("Mismatch Pw", &staff_role, &fixtures::unique_email("mm"), "Pass1234", "Pass5678")
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&r.body, "must be same"));

    // 3. Email exceeding 30 chars (known schema limit in User.email = String(30))
    let long_email = "very.long.email.address.exceeds@example.com";
    assert!(long_email.len() > 30);
    let r = client
        .signup("Long Email", &staff_role, long_email, "Pass1234", "Pass1234")
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&r.body, "maximum 30 characters"));

    // 4. Duplicate email rejected
    let dup_email = fixtures::unique_email("dup");
    let first = client
        .signup("First User", &staff_role, &dup_email, "Pass1234", "Pass1234")
        .await
        .unwrap();
    assert!(first.final_url.contains(routes::LOGIN));

    let second = client
        .signup("Second User", &staff_role, &dup_email.to_uppercase(), "Pass1234", "Pass1234")
        .await
        .unwrap();
    assert!(
        parsers::has_flash_containing(&second.body, "already exists"),
        "expected case-insensitive duplicate email check"
    );
}

#[tokio::test]
async fn rbac_matrix_for_cashier_and_staff_isolation() {
    let config = TestConfig::from_env();
    let cashier = CafeClient::new(config.clone()).unwrap();
    let staff = CafeClient::new(config).unwrap();

    let cashier_email = fixtures::unique_email("csh");
    let staff_email = fixtures::unique_email("stf");

    let c_home = cashier
        .register_and_login_role("cashier", "QA Cashier", &cashier_email, "CashPass1!")
        .await
        .unwrap();
    assert!(c_home.final_url.contains(routes::CASHIER));

    let s_home = staff
        .register_and_login_role("staff", "QA Staff", &staff_email, "StaffPass1!")
        .await
        .unwrap();
    assert!(s_home.final_url.contains(routes::STAFF));

    // Cashier must NOT access /admin or /staff (and being denied clears session)
    let c_to_admin = cashier.get_no_redirect(routes::ADMIN).await.unwrap();
    assert_eq!(c_to_admin.status, 302);
    assert!(c_to_admin.location_path().unwrap_or("").starts_with(routes::LOGIN));

    // Re-login as cashier and test /staff denial
    cashier.login(&cashier_email, "CashPass1!").await.unwrap();
    let c_to_staff = cashier.get_no_redirect(routes::STAFF).await.unwrap();
    assert_eq!(c_to_staff.status, 302);
    assert!(c_to_staff.location_path().unwrap_or("").starts_with(routes::LOGIN));

    // Staff must NOT access /admin or /cashier
    let s_to_admin = staff.get_no_redirect(routes::ADMIN).await.unwrap();
    assert_eq!(s_to_admin.status, 302);
    assert!(s_to_admin.location_path().unwrap_or("").starts_with(routes::LOGIN));

    staff.login(&staff_email, "StaffPass1!").await.unwrap();
    let s_to_cashier = staff.get_no_redirect(routes::CASHIER).await.unwrap();
    assert_eq!(s_to_cashier.status, 302);
    assert!(s_to_cashier.location_path().unwrap_or("").starts_with(routes::LOGIN));
}

#[tokio::test]
async fn login_invalid_credentials_and_logout_flow() {
    let client = CafeClient::new(TestConfig::from_env()).unwrap();
    let role_id = client.role_id_by_name("staff").await.unwrap();
    let email = fixtures::unique_email("log");
    client
        .signup("QA Login", &role_id, &email, "Correct1!", "Correct1!")
        .await
        .unwrap();

    // Wrong password
    let bad = client.login(&email, "WrongPass!").await.unwrap();
    assert!(parsers::has_flash_containing(&bad.body, "Invalid email or password"));

    // Valid login
    let ok = client.login(&email, "Correct1!").await.unwrap();
    assert!(ok.final_url.contains(routes::STAFF));

    // Logout clears session
    let lo = client.logout().await.unwrap();
    assert_eq!(lo.status, 302);
    assert!(lo.location_path().unwrap_or("").contains(routes::LOGIN));

    let after = client.get_no_redirect(routes::STAFF).await.unwrap();
    assert_eq!(after.status, 302);
    assert!(after.location_path().unwrap_or("").starts_with(routes::LOGIN));
}

#[tokio::test]
async fn regression_check_login_template_preserves_next_parameter() {
    // CONFIRMED DEFECT (DEF-001): templates/login.html omits <input type="hidden" name="next">.
    let config = TestConfig::from_env();
    let client = CafeClient::new(config.clone()).unwrap();
    let resp = client.get("/login?next=/staff").await.unwrap();
    let has_next = parsers::login_has_hidden_next_input(&resp.body);

    if config.strict_known_bugs {
        assert!(
            has_next,
            "DEF-001 STILL OPEN: /login form is missing <input type=\"hidden\" name=\"next\">"
        );
    } else if !has_next {
        eprintln!("[KNOWN DEFECT DEF-001] /login form is missing hidden `next` input; post-login redirect to requested page is broken.");
    }
}
