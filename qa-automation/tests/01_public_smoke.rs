use quick_cafe_qa::client::CafeClient;
use quick_cafe_qa::config::TestConfig;
use quick_cafe_qa::parsers;
use quick_cafe_qa::selectors::routes;

#[tokio::test]
async fn public_pages_return_200_and_expected_content() {
    let client = CafeClient::new(TestConfig::from_env()).unwrap();

    let home = client.get(routes::ROOT).await.unwrap();
    assert_eq!(home.status, 200);
    assert!(home.body.contains("Quick Cafe Canteen"));
    assert!(home.body.contains("Explore Menu"));

    let home_alias = client.get(routes::HOME).await.unwrap();
    assert_eq!(home_alias.status, 200);

    let about = client.get(routes::ABOUT).await.unwrap();
    assert_eq!(about.status, 200);
    assert!(about.body.contains("About Quick Cafe"));
    assert!(about.body.contains("Our Features"));

    let order = client.get(routes::ORDER).await.unwrap();
    assert_eq!(order.status, 200);
    assert!(order.body.contains("Your order list is empty."));
}

#[tokio::test]
async fn menu_renders_items_tabs_search_and_valid_static_images() {
    let client = CafeClient::new(TestConfig::from_env()).unwrap();
    let resp = client.get(routes::MENU).await.unwrap();
    assert_eq!(resp.status, 200);

    // Search bar must appear on /menu
    assert!(resp.body.contains("id=\"searchInput\""), "search bar missing on /menu");

    // Category tabs must all be present
    for tab_id in ["pills-all", "pills-breakfast", "pills-lunch", "pills-beverage"] {
        assert!(resp.body.contains(tab_id), "missing category tab {tab_id}");
    }

    let items = parsers::parse_menu_cards(&resp.body);
    assert!(!items.is_empty(), "expected seeded menu items on /menu");

    for item in &items {
        assert!(!item.name.is_empty(), "menu item has empty name");
        assert!(item.price > 0.0, "menu item '{}' has non-positive price {}", item.name, item.price);
        if item.is_available {
            assert!(item.item_id.is_some(), "available item '{}' missing item_id in Order link", item.name);
        }
    }

    // Spot-check that every menu image URL actually resolves with HTTP 200
    for src in parsers::extract_image_srcs(&resp.body) {
        let img = client.get(&src).await.unwrap();
        assert_eq!(
            img.status, 200,
            "broken static image reference on /menu: {src} returned {}",
            img.status
        );
    }
}

#[tokio::test]
async fn search_bar_only_rendered_on_menu_page() {
    let client = CafeClient::new(TestConfig::from_env()).unwrap();
    for path in [routes::HOME, routes::ABOUT, routes::ORDER] {
        let resp = client.get(path).await.unwrap();
        assert!(
            !resp.body.contains("id=\"searchInput\""),
            "search bar should only render on /menu, found on {path}"
        );
    }
}

#[tokio::test]
async fn invalid_token_and_payment_status_handled_cleanly() {
    let client = CafeClient::new(TestConfig::from_env()).unwrap();

    // Non-existent digital token flashes "Token not found." and redirects home
    let tok = client.get_no_redirect("/digital_token/TKN-0000").await.unwrap();
    assert!(tok.is_redirect(), "expected redirect for missing token, got {}", tok.status);

    let tok_follow = client.get("/digital_token/TKN-0000").await.unwrap();
    assert!(
        parsers::has_flash_containing(&tok_follow.body, "Token not found"),
        "expected 'Token not found' flash, got {:?}",
        parsers::extract_flash_messages(&tok_follow.body)
    );

    // Non-existent payment status returns 404
    let ps = client.get("/payment_status/does-not-exist-999").await.unwrap();
    assert_eq!(ps.status, 404);

    // Direct /payment without pending_order redirects to /order
    let pay = client.get_no_redirect(routes::PAYMENT).await.unwrap();
    assert!(pay.is_redirect());
    assert!(pay.location_path().unwrap_or("").contains(routes::ORDER));
}

#[tokio::test]
async fn unknown_route_returns_404() {
    let client = CafeClient::new(TestConfig::from_env()).unwrap();
    let resp = client.get("/definitely-not-a-route-qa").await.unwrap();
    assert_eq!(resp.status, 404);
}
