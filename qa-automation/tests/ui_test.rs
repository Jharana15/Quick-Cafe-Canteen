use quick_cafe_qa::unique_ref;
use std::env;
use std::time::Duration;
use thirtyfour::prelude::*;
use tokio::time::sleep;

/// Pause briefly between steps so you can watch the UI flow live on screen.
/// Set `UI_DELAY_MS=0` to run fast without pauses.
async fn pause(step: &str) {
    println!("[UI] {step}");
    let ms: u64 = env::var("UI_DELAY_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1000);
    if ms > 0 {
        sleep(Duration::from_millis(ms)).await;
    }
}

/// Visible Chrome UI test (NO headless mode — a real browser window opens!).
/// Run with:
///   1. Start chromedriver:  chromedriver --port=9515
///   2. Run test:            cargo test --features ui --test ui_test -- --nocapture
#[tokio::test]
async fn test_visible_ui_customer_flow() -> WebDriverResult<()> {
    let base_url = env::var("BASE_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:5000".to_string())
        .trim_end_matches('/')
        .to_string();
    let webdriver_url =
        env::var("WEBDRIVER_URL").unwrap_or_else(|_| "http://127.0.0.1:9515".to_string());

    let mut caps = DesiredCapabilities::chrome();
    // NOTE: No "--headless" flag, so Chrome opens visibly on your screen.
    caps.add_arg("--start-maximized")?;

    let driver = WebDriver::new(&webdriver_url, caps).await?;

    let result: WebDriverResult<()> = async {
        // 1. Open Home page & click Explore Menu
        driver.goto(format!("{base_url}/home")).await?;
        pause("Opened /home — clicking 'Explore Menu'").await;
        driver.find(By::Css("a.btn.btn-primary")).await?.click().await?;

        // 2. Click category tabs on /menu
        pause("Switched to /menu — testing Breakfast tab").await;
        driver
            .find(By::Css("button[data-bs-target='#pills-breakfast']"))
            .await?
            .click()
            .await?;

        pause("Testing Lunch tab").await;
        driver
            .find(By::Css("button[data-bs-target='#pills-lunch']"))
            .await?
            .click()
            .await?;

        pause("Testing Beverage tab").await;
        driver
            .find(By::Css("button[data-bs-target='#pills-beverage']"))
            .await?
            .click()
            .await?;

        pause("Back to All Items tab").await;
        driver
            .find(By::Css("button[data-bs-target='#pills-all']"))
            .await?
            .click()
            .await?;

        // 3. Test live JavaScript search bar
        let search = driver.find(By::Css("#searchInput")).await?;
        search.send_keys("momo").await?;
        pause("Typed 'momo' in live search bar").await;

        let cards = driver.find_all(By::Css("#pills-all .menu-card-item")).await?;
        let mut visible = 0;
        for card in cards {
            if card.is_displayed().await? {
                visible += 1;
            }
        }
        assert!(visible >= 1, "Expected at least 1 visible card matching 'momo'");

        // Clear search like a real user (fires the JS `input` event so hidden cards reappear)
        search.send_keys(Key::Control + "a").await?;
        search.send_keys(Key::Backspace).await?;
        // Ensure Bootstrap finishes returning to All Items & JS unhides all cards
        let order_btn = driver
            .find(By::Css("#pills-all .menu-card-item a.btn.btn-primary"))
            .await?;
        order_btn.wait_until().displayed().await?;
        order_btn.scroll_into_view().await?;
        pause("Cleared search — clicking 'Order' on first item").await;
        order_btn.click().await?;

        // 4. Open /order and place the order
        driver.goto(format!("{base_url}/order")).await?;
        pause("Opened /order — entering customer name").await;
        driver
            .find(By::Css("input[name='customer_name']"))
            .await?
            .send_keys("Live UI Demo")
            .await?;
        pause("Clicking 'Place Token Order'").await;
        driver
            .find(By::Css("form[action='/place_order'] button[type='submit']"))
            .await?
            .click()
            .await?;

        // 5. On /payment, expand QR section and test JS button hide/show
        pause("Opened /payment — expanding QR scan section").await;
        driver
            .find(By::Css("button[data-bs-target='#qrBox']"))
            .await?
            .click()
            .await?;

        let ref_input = driver.query(By::Css("#reference")).first().await?;
        ref_input.wait_until().displayed().await?;
        let paid_btn = driver.find(By::Css("#paidBtn")).await?;

        // Short ID (< 4 chars) -> button must remain hidden
        ref_input.send_keys("AB").await?;
        pause("Typed 'AB' (< 4 chars) — button must stay hidden").await;
        assert!(
            !paid_btn.is_displayed().await?,
            "Button should stay hidden for short reference ID"
        );

        // Valid ID -> button becomes visible & clickable
        let ref_id = unique_ref("UI");
        ref_input.send_keys(Key::Control + "a").await?;
        ref_input.send_keys(Key::Backspace).await?;
        ref_input.send_keys(&ref_id).await?;
        paid_btn.wait_until().displayed().await?;
        paid_btn.scroll_into_view().await?;
        pause(&format!("Typed '{ref_id}' — button appeared, submitting")).await;
        paid_btn.click().await?;

        // 6. Verify waiting status page
        let body_text = driver.find(By::Css("body")).await?.text().await?;
        assert!(
            body_text.contains("Waiting for verification"),
            "Expected pending verification page after submitting QR payment"
        );
        assert!(body_text.contains(&ref_id));
        pause("SUCCESS: Waiting for cashier verification page displayed!").await;
        Ok(())
    }
    .await;

    // Always close Chrome cleanly at the end
    let _ = driver.quit().await;
    result
}
