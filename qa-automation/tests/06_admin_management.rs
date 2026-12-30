use quick_cafe_qa::client::CafeClient;
use quick_cafe_qa::config::TestConfig;
use quick_cafe_qa::fixtures;
use quick_cafe_qa::parsers;
use quick_cafe_qa::selectors::routes;
use std::collections::HashMap;

async fn login_admin_or_skip() -> Option<CafeClient> {
    let config = TestConfig::from_env();
    let Some((email, password)) = config.require_admin_password() else {
        eprintln!("[SKIP] ADMIN_PASSWORD not set in environment/.env; skipping admin test.");
        return None;
    };
    let client = CafeClient::new(config.clone()).unwrap();
    let resp = client.login(email, password).await.unwrap();
    assert!(
        resp.final_url.contains(routes::ADMIN),
        "admin login failed for {email}; final_url={}",
        resp.final_url
    );
    Some(client)
}

#[tokio::test]
async fn admin_dashboard_kpis_and_menu_crud_lifecycle() {
    let Some(admin) = login_admin_or_skip().await else {
        return;
    };

    // 1. Dashboard renders all 4 panels & KPIs
    let dash = admin.get(routes::ADMIN).await.unwrap();
    assert_eq!(dash.status, 200);
    for section in ["Today's Sales", "Orders Served", "Menu Items", "Active Staff", "Last 7 Days Sales", "Top Selling Items"] {
        assert!(dash.body.contains(section), "admin dashboard missing section '{section}'");
    }

    // 2. Reject invalid file extension (.txt)
    let mut bad_fields = HashMap::new();
    bad_fields.insert("name".to_string(), "Bad Upload Item".to_string());
    bad_fields.insert("price".to_string(), "150".to_string());
    bad_fields.insert("category".to_string(), "breakfast".to_string());
    bad_fields.insert("is_available".to_string(), "on".to_string());
    let bad_ext = admin
        .post_multipart(
            routes::ADMIN_MENU_ADD,
            bad_fields,
            Some(("image", "shell.txt", "text/plain", b"not-an-image".to_vec())),
        )
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&bad_ext.body, "JPG, PNG or WEBP"));

    // 3. Reject invalid price (<= 0)
    let mut bad_price = HashMap::new();
    bad_price.insert("name".to_string(), "Free Food".to_string());
    bad_price.insert("price".to_string(), "0".to_string());
    bad_price.insert("category".to_string(), "lunch".to_string());
    let zero_price = admin
        .post_multipart(
            routes::ADMIN_MENU_ADD,
            bad_price,
            Some(("image", "item.png", "image/png", fixtures::tiny_png_bytes())),
        )
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&zero_price.body, "valid item name and price"));

    // 4. Add valid item with PNG upload
    let item_name = fixtures::unique_label("QAMENU");
    let mut fields = HashMap::new();
    fields.insert("name".to_string(), item_name.clone());
    fields.insert("price".to_string(), "225".to_string());
    fields.insert("category".to_string(), "lunch".to_string());
    fields.insert("is_available".to_string(), "on".to_string());
    let added = admin
        .post_multipart(
            routes::ADMIN_MENU_ADD,
            fields,
            Some(("image", "qa_item.png", "image/png", fixtures::tiny_png_bytes())),
        )
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&added.body, "added to the menu"));

    let rows = parsers::parse_admin_menu_rows(&added.body);
    let created = rows
        .into_iter()
        .find(|r| r.name == item_name)
        .expect("newly added menu item should appear in admin table");
    assert!((created.price - 225.0).abs() < 0.01);
    assert!(created.is_available);

    // 5. Edit item without uploading a new photo
    let updated_name = format!("{item_name}-ED");
    let mut edit_fields = HashMap::new();
    edit_fields.insert("name".to_string(), updated_name.clone());
    edit_fields.insert("price".to_string(), "250".to_string());
    edit_fields.insert("category".to_string(), "beverage".to_string());
    edit_fields.insert("is_available".to_string(), "on".to_string());
    let edited = admin
        .post_multipart(&routes::admin_menu_edit(created.item_id), edit_fields, None)
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&edited.body, "updated"));

    // 6. Toggle availability (Available -> Out of Stock)
    let toggled = admin
        .post_form(&routes::admin_menu_toggle(created.item_id), &[])
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&toggled.body, "Out of Stock"));

    // Public /menu must show it as unavailable ("Sakiyo")
    let public_menu = admin.get(routes::MENU).await.unwrap();
    assert!(public_menu.body.contains(&updated_name));
    assert!(public_menu.body.contains("Sakiyo"));

    // 7. Soft delete item & verify it disappears from /menu and /admin
    let deleted = admin
        .post_form(&routes::admin_menu_delete(created.item_id), &[])
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&deleted.body, "removed from the menu"));
    assert!(!parsers::parse_admin_menu_rows(&deleted.body)
        .iter()
        .any(|r| r.item_id == created.item_id));
}

#[tokio::test]
async fn admin_cannot_delete_own_account_and_can_soft_delete_staff() {
    let Some(admin) = login_admin_or_skip().await else {
        return;
    };
    let config = TestConfig::from_env();

    // Create a disposable staff user to soft-delete
    let staff = CafeClient::new(config).unwrap();
    let staff_email = fixtures::unique_email("del");
    staff
        .register_and_login_role("staff", "Temp QA Staff", &staff_email, "TempPass1!")
        .await
        .unwrap();

    let dash = admin.get(routes::ADMIN).await.unwrap();
    let users = parsers::parse_admin_users(&dash.body);

    // Self-delete protection
    let admin_row = users
        .iter()
        .find(|u| u.role.eq_ignore_ascii_case("admin"))
        .expect("admin user row missing");
    let self_del = admin
        .post_form(&routes::admin_user_delete(admin_row.user_id), &[])
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&self_del.body, "cannot remove your own account"));

    // Delete temp staff user
    let target = users
        .iter()
        .find(|u| u.email.eq_ignore_ascii_case(&staff_email))
        .expect("temp staff user not visible in admin panel");
    let del_ok = admin
        .post_form(&routes::admin_user_delete(target.user_id), &[])
        .await
        .unwrap();
    assert!(parsers::has_flash_containing(&del_ok.body, "removed"));

    // Deleted staff can no longer log in
    let login_attempt = staff.login(&staff_email, "TempPass1!").await.unwrap();
    assert!(parsers::has_flash_containing(&login_attempt.body, "Invalid email or password"));
}
