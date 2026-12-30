use anyhow::Result;
use chrono::Utc;
use quick_cafe_qa::client::CafeClient;
use quick_cafe_qa::config::TestConfig;
use quick_cafe_qa::models::{SmokeCheckResult, SmokeReport};
use quick_cafe_qa::parsers;
use quick_cafe_qa::selectors::routes;
use std::fs;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

/// Lightweight CLI smoke checker & JSON report generator (`cargo run --bin qa-runner`).
#[tokio::main]
async fn main() -> Result<ExitCode> {
    let config = TestConfig::from_env();
    let client = CafeClient::new(config.clone())?;

    println!("============================================================");
    println!(" Quick-Cafe-Canteen QA Smoke Runner (Rust)");
    println!(" Target: {}", config.base_url);
    println!("============================================================");

    let endpoints = vec![
        ("Home (root)", routes::ROOT, 200, "Quick Cafe"),
        ("Home (/home)", routes::HOME, 200, "Explore Menu"),
        ("Menu page", routes::MENU, 200, "All Items"),
        ("About page", routes::ABOUT, 200, "About Quick Cafe"),
        ("Order page (empty)", routes::ORDER, 200, "Your Canteen Order"),
        ("Login page", routes::LOGIN, 200, "Login to Quick Cafe"),
        ("Signup page", routes::SIGNUP, 200, "Create a new account"),
        ("Admin auth gate", routes::ADMIN, 302, "/login"),
        ("Cashier auth gate", routes::CASHIER, 302, "/login"),
        ("Staff auth gate", routes::STAFF, 302, "/login"),
    ];

    let mut checks = Vec::new();
    for (name, path, expected_status, marker) in endpoints {
        let start = Instant::now();
        let result = if expected_status == 302 {
            client.get_no_redirect(path).await
        } else {
            client.get(path).await
        };
        let latency_ms = start.elapsed().as_millis();

        let check = match result {
            Ok(resp) => {
                let status_ok = resp.status == expected_status;
                let marker_ok = if expected_status == 302 {
                    resp.location_path()
                        .map(|loc| loc.contains(marker))
                        .unwrap_or(false)
                } else {
                    resp.body.contains(marker)
                };
                let passed = status_ok && marker_ok;
                let detail = if passed {
                    if expected_status == 302 {
                        format!("redirected to {}", resp.location.unwrap_or_default())
                    } else {
                        "OK".to_string()
                    }
                } else {
                    format!(
                        "expected status={expected_status} marker='{marker}', got status={} location={:?}",
                        resp.status, resp.location
                    )
                };
                SmokeCheckResult {
                    name: name.to_string(),
                    endpoint: path.to_string(),
                    status_code: resp.status,
                    passed,
                    latency_ms,
                    detail,
                }
            }
            Err(err) => SmokeCheckResult {
                name: name.to_string(),
                endpoint: path.to_string(),
                status_code: 0,
                passed: false,
                latency_ms,
                detail: format!("network error: {err}"),
            },
        };

        let badge = if check.passed { "[PASS]" } else { "[FAIL]" };
        println!(
            "{badge} {:<20} {:<10} {:>3} ({:>4} ms) - {}",
            check.name, check.endpoint, check.status_code, check.latency_ms, check.detail
        );
        checks.push(check);
    }

    // Bonus DOM health check: menu items & static images
    if let Ok(menu_resp) = client.get(routes::MENU).await {
        let items = parsers::parse_menu_cards(&menu_resp.body);
        println!("------------------------------------------------------------");
        println!(" Menu catalog parsed: {} items visible on /menu", items.len());
    }

    let passed = checks.iter().filter(|c| c.passed).count();
    let failed = checks.len() - passed;
    let report = SmokeReport {
        target_url: config.base_url.clone(),
        executed_at: Utc::now().to_rfc3339(),
        total: checks.len(),
        passed,
        failed,
        checks,
    };

    fs::create_dir_all(&config.report_dir)?;
    let report_path = Path::new(&config.report_dir).join("smoke_report.json");
    fs::write(&report_path, serde_json::to_string_pretty(&report)?)?;

    println!("------------------------------------------------------------");
    println!(
        " Summary: {}/{} passed, {} failed | Report: {}",
        report.passed,
        report.total,
        report.failed,
        report_path.display()
    );
    println!("============================================================");

    if failed > 0 {
        Ok(ExitCode::FAILURE)
    } else {
        Ok(ExitCode::SUCCESS)
    }
}
