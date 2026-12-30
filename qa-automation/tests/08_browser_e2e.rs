//! Optional headless/headed Chrome UI E2E tests (Page Object Model via `thirtyfour`).
//! Run with:
//!   1. Start chromedriver on port 9515
//!   2. Start Quick-Cafe-Canteen on http://127.0.0.1:5000 (isolated test DB!)
//!   3. `cargo test --features browser-e2e --test 08_browser_e2e`

use quick_cafe_qa::config::TestConfig;
use quick_cafe_qa::fixtures;
use quick_cafe_qa::ui::driver::spawn_chrome;
use quick_cafe_qa::ui::pages::{MenuPage, OrderPage, PaymentPage};
use thirtyfour::prelude::*;

#[tokio::test]
async fn ui_e2e_menu_search_order_and_qr_button_gate() -> anyhow::Result<()> {
    let config = TestConfig::from_env();
    let driver = spawn_chrome(&config).await?;

    let result: anyhow::Result<()> = async {
        // 1. Open Menu and test live JavaScript search
        let menu = MenuPage {
            driver: &driver,
            config: &config,
        };
        menu.open().await?;
        menu.search("momo").await?;
        let visible_cards = driver
            .find_all(By::Css("#pills-all .menu-card-item"))
            .await?;
        let mut shown_count = 0;
        for card in visible_cards {
            if card.is_displayed().await? {
                shown_count += 1;
            }
        }
        assert!(shown_count >= 1, "expected at least 1 card matching 'momo'");

        // Clear search and add first available item
        menu.search("").await?;
        menu.click_first_available_order().await?;

        // 2. Navigate to /order and place token order
        let order = OrderPage {
            driver: &driver,
            config: &config,
        };
        order.open().await?;
        order.place_order("Browser QA Student").await?;

        // 3. On /payment expand QR section and confirm button stays hidden until valid ref typed
        let payment = PaymentPage { driver: &driver };
        payment.expand_qr().await?;
        let submit_btn = payment.submit_btn().await?;
        assert!(
            !submit_btn.is_displayed().await?,
            "I-have-paid button must stay hidden before valid Transaction ID is entered"
        );

        let ref_id = fixtures::unique_reference("UI");
        payment.enter_reference_and_submit(&ref_id).await?;

        let body_text = driver.find(By::Css("body")).await?.text().await?;
        assert!(
            body_text.contains("Waiting for verification"),
            "expected pending verification page after QR submit"
        );
        assert!(body_text.contains(&ref_id));
        Ok(())
    }
    .await;

    let _ = driver.quit().await;
    result
}
