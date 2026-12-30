# Quick-Cafe-Canteen — Rust QA Automation Framework

A layered, production-grade **Rust QA automation framework** built for the **Quick-Cafe-Canteen** Flask web application. It validates public pages, authentication & RBAC isolation, customer cart & QR payment verification, cashier counter POS operations, kitchen display (KDS) state transitions, admin CRUD, eSewa HMAC-SHA256 callback security, and optional browser E2E flows.

---

## 1. Architecture

```text
├── .github/workflows/qa.yml    # (at repo root) GitHub Actions CI pipeline
├── qa-automation/
│   ├── Cargo.toml              # Optional Cargo features: db-checks, browser-e2e, full
│   ├── .env.example            # Environment config template
│   ├── scripts/
│   │   ├── start_test_server.ps1   # Safely backs up DB & starts Flask for QA
│   │   ├── run_tests.ps1           # Windows PowerShell suite runner
│   │   └── run_tests.sh            # Linux / macOS / CI suite runner
├── src/
│   ├── config.rs               # Env-driven TestConfig
│   ├── client.rs               # Cookie-isolated CafeClient (follow + no-redirect + multipart)
│   ├── models.rs               # Strongly typed domain structs
│   ├── selectors.rs            # Centralized routes & CSS selectors
│   ├── parsers.rs              # scraper HTML parsers (flashes, menu, users, pending payments, KDS)
│   ├── fixtures.rs             # Unique test data builders (emails <= 30 chars, refs, 1x1 PNG)
│   ├── esewa.rs                # HMAC-SHA256 eSewa ePay v2 signer & tamper helper
│   ├── db.rs                   # (optional `db-checks`) Read-only SQLite state assertions
│   ├── ui/                     # (optional `browser-e2e`) Page Object Model via thirtyfour
│   └── main.rs                 # `qa-runner` CLI smoke tool -> JSON report
└── tests/
    ├── 01_public_smoke.rs      # Routes, menu catalog, category tabs, images, 404 handling
    ├── 02_auth_and_rbac.rs     # Signup rules, Admin escalation block, RBAC matrix, logout, DEF-001
    ├── 03_customer_order_qr.rs # Add/update/remove cart, QR ref validation, duplicate ref defense
    ├── 04_cashier_workflow.rs  # Cash/Digital POS, price-tampering resistance, approve/reject, verify/serve
    ├── 05_kitchen_staff_kds.rs # Strict Pending -> Preparing -> Ready -> Completed state machine
    ├── 06_admin_management.rs  # KPIs, Menu CRUD + multipart photo upload, self-delete block
    ├── 07_security_and_esewa.rs# eSewa HMAC forgery/tamper, open redirects, SQLi/XSS, DEF-002/DEF-004
    └── 08_browser_e2e.rs       # (optional `browser-e2e`) Real Chrome UI E2E flow
```

### Why this design?
- **Fast & zero-browser core**: Default `cargo test` uses `reqwest` (`rustls-tls`, no OpenSSL needed!) + `scraper`, running all HTTP/DOM/RBAC/Security suites in seconds.
- **Cookie-jar session isolation**: Each `CafeClient` represents a separate user session (Customer A, Customer B, Cashier, Staff, Admin) so multi-actor workflows run truthfully end-to-end.
- **Follow + No-Redirect dual client**: Lets tests assert exact HTTP `302` status codes, `Location` headers, and open-redirect defenses without losing cookie state.
- **Known-defect toggle (`STRICT_KNOWN_BUGS`)**: Open defects discovered during the QA audit (`DEF-001`, `DEF-002`, `DEF-004`) log clear warnings by default so CI stays usable; flip `STRICT_KNOWN_BUGS=true` after fixing them to enforce regression protection.
- **Optional feature flags**:
  - `--features db-checks` → enables read-only SQLite assertions (`rusqlite` bundled).
  - `--features browser-e2e` → enables real Chrome E2E tests (`thirtyfour` Page Object Model).

---

## 2. Prerequisites & One-Time Setup

### Step 1: Install Rust (`rustup`)
Currently Rust is **not installed** on this machine (MSVC Build Tools **14.51.36231** are already installed via Visual Studio Community, so Rust will work out of the box!).

```powershell
winget install Rustlang.Rustup
```
Close and reopen your terminal, then verify:
```powershell
rustc --version
cargo --version
```

### Step 2: Restore `run.py` in the app repo (CRITICAL!)
During QA inspection, `run.py` was found **deleted in the working tree** of `C:\Users\princ\Desktop\Quick-Cafe-Canteen\Quick-Cafe-Canteen`. Restore it before starting Flask:
```powershell
git -C "C:\Users\princ\Desktop\Quick-Cafe-Canteen\Quick-Cafe-Canteen" restore run.py
```

### Step 3: Create `.env`
```powershell
cd "C:\Users\princ\Desktop\Quick-Cafe-Canteen\Quick-Cafe-Canteen\qa-automation"
Copy-Item .env.example .env
```
Update `ADMIN_PASSWORD` in `.env` to match the password you pass when starting the test server.

---

## 3. How to Run the Tests

### Terminal 1 — Start Quick-Cafe-Canteen safely
```powershell
cd "C:\Users\princ\Desktop\Quick-Cafe-Canteen\Quick-Cafe-Canteen\qa-automation"
.\scripts\start_test_server.ps1 -AdminPassword "ChangeMeAdmin123!"
```
> **Safety Note:** The script creates a backup copy at `instance\quick_cafe.qa_backup.db` the first time it runs. After testing, copy it back over `instance\quick_cafe.db` to wipe QA test records.

### Terminal 2 — Run automation suites
```powershell
cd "C:\Users\princ\Desktop\Quick-Cafe-Canteen\Quick-Cafe-Canteen\qa-automation"

# Quick health/smoke check + JSON report (reports/smoke_report.json)
.\scripts\run_tests.ps1 -Suite smoke

# Run everything (smoke + all 7 HTTP/DOM/RBAC/Security test binaries)
.\scripts\run_tests.ps1 -Suite all -AdminPassword "ChangeMeAdmin123!"

# Run a single suite
.\scripts\run_tests.ps1 -Suite auth
.\scripts\run_tests.ps1 -Suite cashier
.\scripts\run_tests.ps1 -Suite kds
.\scripts\run_tests.ps1 -Suite admin -AdminPassword "ChangeMeAdmin123!"
.\scripts\run_tests.ps1 -Suite security

# Enforce strict failure on currently-open audit defects (DEF-001, DEF-002, DEF-004)
.\scripts\run_tests.ps1 -Suite all -StrictKnownBugs -AdminPassword "ChangeMeAdmin123!"
```

### Running optional Browser E2E (`thirtyfour`)
1. Download `chromedriver.exe` matching your installed Chrome version.
2. Start it in another terminal: `chromedriver --port=9515`
3. Run:
```powershell
.\scripts\run_tests.ps1 -Suite browser
```

### Running directly with `cargo`
```powershell
cargo run --bin qa-runner
cargo test -- --test-threads=1
cargo test --test 04_cashier_workflow -- --nocapture --test-threads=1
cargo test --features db-checks -- --test-threads=1
```

> **Why `--test-threads=1`?** SQLite (`quick_cafe.db`) allows a single writer at a time. Running integration tests sequentially prevents transient `database is locked` errors.

---

## 4. Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `cargo is not recognized` | Rust not installed or shell not restarted | Run `winget install Rustlang.Rustup` and open a new terminal |
| `npm.ps1 cannot be loaded` | Windows PowerShell execution policy | For `.ps1` scripts, run `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned` or invoke with `powershell -ExecutionPolicy Bypass -File .\scripts\run_tests.ps1` |
| `run.py is missing` | Uncommitted deletion in app repo | `git -C "C:\Users\princ\Desktop\Quick-Cafe-Canteen\Quick-Cafe-Canteen" restore run.py` |
| `[SKIP] ADMIN_PASSWORD not set` | Env var / `.env` missing | Set `ADMIN_PASSWORD` in `.env` or pass `-AdminPassword "..."` |
| `database is locked` | Parallel writes against SQLite | Always pass `--test-threads=1` |
| `failed to connect to WebDriver at 127.0.0.1:9515` | `chromedriver` not running | Start `chromedriver --port=9515` before `-Suite browser` |

---

## 5. Manual Testing Docs

See [`../docs/manual-testing/`](../docs/manual-testing/) for the complete manual QA package:
- [01_TEST_PLAN.md](../docs/manual-testing/01_TEST_PLAN.md) — Master Test Plan
- [02_TEST_CASES.md](../docs/manual-testing/02_TEST_CASES.md) — 75 detailed manual test cases
- [03_TRACEABILITY_MATRIX.md](../docs/manual-testing/03_TRACEABILITY_MATRIX.md) — Route/Requirement ↔ Manual ↔ Automated mapping
- [04_DEFECTS_AND_FINDINGS.md](../docs/manual-testing/04_DEFECTS_AND_FINDINGS.md) — Real bugs found during code audit
- [05_EXECUTION_TEMPLATES.md](../docs/manual-testing/05_EXECUTION_TEMPLATES.md) — Regression checklist, bug report & sign-off templates
