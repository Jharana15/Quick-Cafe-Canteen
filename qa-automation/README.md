# Quick-Cafe-Canteen — Simple Rust QA Automation

A small, beginner-friendly **Rust automated test project** for our college minor project (**Quick-Cafe-Canteen**).
It uses only 4 crates (`tokio`, `reqwest`, `scraper`, `uuid`) and puts all tests in one clean file so it's easy to run and explain during presentation/viva.

## Project Structure

```text
qa-automation/
├── Cargo.toml            # Dependencies (4 core crates + optional thirtyfour for UI)
├── src/lib.rs            # Simple TestClient helper (GET/POST + cookies + parsers)
├── tests/cafe_tests.rs   # 12 fast HTTP end-to-end tests
├── tests/ui_test.rs      # 1 visible Chrome browser UI flow test (optional)
└── README.md             # This guide
```

## How to Run (Step by Step)

### 1. Install Rust (one time)
```powershell
winget install Rustlang.Rustup
```
Close and reopen your terminal, then check:
```powershell
rustc --version
cargo --version
```

### 2. Restore `run.py` (if missing)
```powershell
git -C "C:\Users\princ\Desktop\Quick-Cafe-Canteen\Quick-Cafe-Canteen" restore run.py
```

### 3. Terminal 1 — Start the Flask App
*(Back up `instance/quick_cafe.db` first if you want to restore clean data after testing.)*
```powershell
cd "C:\Users\princ\Desktop\Quick-Cafe-Canteen\Quick-Cafe-Canteen"
$env:ADMIN_PASSWORD = "Admin123!"
C:\Users\princ\Desktop\Quick-Cafe-Canteen\venv\Scripts\python.exe run.py
```

### 4. Terminal 2 — Run the Rust Tests
```powershell
cd "C:\Users\princ\Desktop\Quick-Cafe-Canteen\Quick-Cafe-Canteen\qa-automation"
$env:ADMIN_PASSWORD = "Admin123!"
cargo test -- --test-threads=1
```

> **Why `--test-threads=1`?** SQLite only handles one write at a time, so running tests one-by-one prevents `"database is locked"` errors.

To run just one test:
```powershell
cargo test test_09_cashier_approves_customer_qr_payment -- --nocapture
```

## What the 12 Tests Check

| # | Test Name | What it Verifies |
|---|---|---|
| 1 | `test_01_public_pages_load` | `/`, `/home`, `/menu`, `/about`, `/order`, `/login`, `/signup` return 200 |
| 2 | `test_02_unknown_page_returns_404` | Invalid URL returns HTTP 404 |
| 3 | `test_03_protected_pages_redirect_to_login` | Guests are redirected away from `/admin`, `/cashier`, `/staff` |
| 4 | `test_04_signup_validation_and_no_admin_option` | No Admin option on signup; rejects short pw, mismatch, duplicate email |
| 5 | `test_05_invalid_login_shows_error` | Wrong login shows error message |
| 6 | `test_06_role_isolation_cashier_and_staff` | Cashier & Staff cannot open each other's or Admin's dashboard |
| 7 | `test_07_customer_cart_and_qr_payment_submission` | Add item, place order, submit QR ref (no token yet), block duplicate ref |
| 8 | `test_08_cashier_create_order_and_verify_token` | Cashier creates cash order, verifies token, marks served |
| 9 | `test_09_cashier_approves_customer_qr_payment` | Cashier approves QR payment → customer gets token |
| 10 | `test_10_cashier_rejects_customer_qr_payment` | Cashier rejects QR payment → customer sees "Payment rejected" |
| 11 | `test_11_kitchen_staff_status_workflow` | Staff moves order `Pending → Preparing → Ready → Completed` |
| 12 | `test_12_admin_dashboard_loads` | Admin logs in & sees KPIs + menu management (skips if `ADMIN_PASSWORD` unset) |

## Optional: Watch the UI Test Live in Chrome

`tests/ui_test.rs` opens a **real visible Chrome window** (no headless mode) and pauses ~1 second between each step so you can watch it click tabs, search `"momo"`, place an order, and test the QR button live during your demo/viva.

1. Download **ChromeDriver** matching your Chrome version from Chrome for Testing:
   https://googlechromelabs.github.io/chrome-for-testing/
   *(Your installed Chrome version checked during setup: `159.0.8154.113`)*
2. Start ChromeDriver in a separate terminal:
   ```powershell
   .\chromedriver.exe --port=9515
   ```
3. Run the visible UI test (with Flask already running on port 5000):
   ```powershell
   cd "C:\Users\princ\Desktop\Quick-Cafe-Canteen\Quick-Cafe-Canteen\qa-automation"
   cargo test --features ui --test ui_test -- --nocapture
   ```
   *(Tip: set `$env:UI_DELAY_MS = "1500"` for a slower demo pace, or `"0"` for max speed.)*

## Manual Testing Docs
See [../docs/manual-testing/MANUAL_TEST_PLAN.md](../docs/manual-testing/MANUAL_TEST_PLAN.md) and [../docs/manual-testing/MANUAL_TEST_CASES.md](../docs/manual-testing/MANUAL_TEST_CASES.md).
