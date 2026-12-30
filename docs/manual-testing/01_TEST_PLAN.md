# Quick-Cafe-Canteen — Master Test Plan

| Field | Value |
|---|---|
| **Project** | Quick-Cafe-Canteen (Flask + SQLAlchemy + SQLite + Bootstrap 5) |
| **Document Version** | 1.0 |
| **Prepared By** | Senior QA Engineer |
| **Effective Date** | 2026-12-30 |
| **Target Environment** | Local / Staging (`http://127.0.0.1:5000`) |
| **Companion Automation** | `qa-automation/` (Rust + `reqwest` + `scraper` + optional `thirtyfour`) |

---

## 1. Purpose & Objectives
This Master Test Plan defines the strategy, scope, environments, risks, entry/exit criteria, schedule, and deliverables required to validate **Quick-Cafe-Canteen** before release or academic/production deployment.

Primary QA objectives:
1. Verify all **public customer journeys** (browse menu, search, category filter, cart, order placement, QR payment request, status polling, digital token display).
2. Verify **role-based access control (RBAC)** strictly isolates `Admin`, `Cashier`, and `Staff` (Kitchen) dashboards and blocks privilege escalation via public signup.
3. Verify **payment integrity** (server-side repricing, duplicate transaction reference rejection, Cashier approve/reject idempotency, eSewa ePay v2 HMAC-SHA256 verification).
4. Verify **kitchen workflow integrity** (strict `Pending → Preparing → Ready → Completed` state machine).
5. Identify UI, usability, security, accessibility, and database persistence defects prior to sign-off.

---

## 2. Scope

### 2.1 In Scope
| Module | Routes / Features | Priority |
|---|---|---|
| Public Pages | `/`, `/home`, `/menu`, `/about`, `/order` | High |
| Cart & Ordering | `/add_to_order`, `/update_order`, `/place_order` | Critical |
| QR Payment Flow | `/payment`, `/confirm_payment`, `/payment_status/<public_id>`, `/digital_token/<token_id>` | Critical |
| eSewa ePay v2 (Security/Contract) | `/esewa/start`, `/esewa/success`, `/esewa/failure` | High *(currently disabled in UI & missing template — see DEF-002)* |
| Authentication & Signup | `/signup`, `/login`, `/logout`, `/dashboard` | Critical |
| Cashier Counter (POS) | `/cashier`, `/cashier/create_order`, `/cashier/token/<t>/serve`, `/cashier/payment/<id>/approve`, `/cashier/payment/<id>/reject` | Critical |
| Kitchen Display (KDS) | `/staff`, `/staff?view=completed`, `/staff/token/<t>/status` | High |
| Admin Dashboard | `/admin`, `/admin/menu/add`, `/admin/menu/<id>/edit`, `/admin/menu/<id>/toggle`, `/admin/menu/<id>/delete`, `/admin/user/<id>/delete` | High |
| Non-Functional | Security (OWASP basics: RBAC, CSRF, XSS, SQLi, open redirect, file upload), Responsive UI, Cross-browser (Chrome/Edge) | High |

### 2.2 Out of Scope
- Live production financial settlement with real eSewa / Khalti / FonePay merchant credentials.
- High-concurrency load/stress testing beyond single-node SQLite capacity (documented as a known architectural limit).
- Native mobile apps (web responsive viewports only).
- Penetration testing of hosting OS / cloud infrastructure.

---

## 3. Test Strategy & Levels
1. **Smoke Testing** — Automated via `qa-runner` (`scripts/run_tests.ps1 -Suite smoke`) plus manual 10-minute sanity checklist after every build.
2. **Functional & Integration Testing** — Executed via Rust HTTP/DOM suites (`01`–`06`) and manual exploratory passes against `02_TEST_CASES.md`.
3. **Security & Negative Testing** — Executed via `07_security_and_esewa.rs` + manual checks (URL tampering, role escalation, file upload abuse, session logout/back-button).
4. **End-to-End UI & Usability Testing** — Executed manually on Chrome & Edge across desktop (`1440×900`) and mobile (`390×844`) viewports, optionally backed by `08_browser_e2e.rs`.
5. **Regression Testing** — Full automated suite + P0/P1 manual test cases re-run after every defect fix.

---

## 4. Test Environments & Test Data

### 4.1 Environment Matrix
| Layer | Configuration |
|---|---|
| OS | Windows 10/11 (primary), Ubuntu CI (GitHub Actions) |
| App Runtime | Python 3.14.3, Flask 3.1.3, Flask-SQLAlchemy 3.1.1, Werkzeug 3.1.9 |
| Database | SQLite (`instance/quick_cafe.db`) — **must use backup/disposable copy for QA** |
| Browsers | Google Chrome (latest), Microsoft Edge (latest) |
| Viewports | Desktop `1440×900`, Tablet `768×1024`, Mobile `390×844` |

### 4.2 Standard Test Accounts
| Role | Source | Credentials |
|---|---|---|
| Admin | Seeded via `ADMIN_PASSWORD` env var | `kunwarjharana4@gmail.com` / *(set via env, never commit)* |
| Cashier | Created via `/signup` during QA | `csh_<unique>@qa.test` / `CashPass1!` *(max 30 chars!)* |
| Staff (Kitchen) | Created via `/signup` during QA | `stf_<unique>@qa.test` / `StaffPass1!` *(max 30 chars!)* |
| Customer | Public (no login required) | N/A |

### 4.3 Pre-Test Setup Checklist
- [ ] Restore `run.py` if deleted (`git restore run.py`).
- [ ] Back up `instance/quick_cafe.db` to `instance/quick_cafe.qa_backup.db`.
- [ ] Verify `static/qr.jpeg` and `static/images/*` exist.
- [ ] Start server with explicit `ADMIN_PASSWORD` and `SECRET_KEY`.
- [ ] Confirm `http://127.0.0.1:5000/home` loads with HTTP 200.

---

## 5. Entry & Exit Criteria

### 5.1 Entry Criteria
- Application builds and starts cleanly with zero fatal import/template errors (`run.py` present).
- Database migrations/seeding (`seed_defaults()`) succeed with 3 roles (`Cashier`, `Staff`, `Admin`) and 18 default menu items.
- Test environment URL and credentials are shared with QA.

### 5.2 Exit Criteria (Go / No-Go)
- **100%** of P0 (Critical/Blocker) test cases executed and **Passed**.
- **≥ 95%** of P1 (High) test cases executed and **Passed**; any failures have documented workarounds and owner sign-off.
- **0 open** Critical (S1) security or data-loss defects.
- Rust QA automation suite passes (`qa-runner` + `cargo test -- --test-threads=1`).
- Manual regression checklist signed off in [05_EXECUTION_TEMPLATES.md](05_EXECUTION_TEMPLATES.md).

---

## 6. Risk Register & Mitigation

| Risk ID | Risk Description | Likelihood | Impact | Mitigation |
|---|---|---|---|---|
| R-01 | `run.py` accidentally deleted or uncommitted | High | Blocker | Restore from git; add CI check verifying `run.py` & templates exist |
| R-02 | Real `quick_cafe.db` polluted by manual/auto QA | High | High | Always run `start_test_server.ps1` with DB backup/restore |
| R-03 | No CSRF protection allows forged Admin/Cashier POSTs | Medium | High | Log as DEF-004; recommend Flask-WTF CSRFProtect before prod |
| R-04 | `User.email` limited to 30 chars rejects real student emails | High | Medium | Test boundary lengths explicitly (DEF-006); recommend `String(120)` |
| R-05 | SQLite single-writer lock under concurrent rush-hour orders | Medium | High | Test sequentially (`--test-threads=1`); migrate to PostgreSQL for prod |
| R-06 | Missing `esewa_redirect.html` causes HTTP 500 if `/esewa/start` hit | High | High | Keep button disabled & track DEF-002 until template implemented |
| R-07 | Cashier approves QR payment after item went Out of Stock | Medium | Medium | Document as DEF-008; add availability re-check test |

---

## 7. Defect Severity & Priority Definitions
- **S1 — Critical / Blocker**: App crash, HTTP 500 on core flow, auth bypass, privilege escalation, payment/price tampering, data loss. *(Fix immediately)*
- **S2 — High**: Core feature broken with no workaround (e.g. cannot issue token, KDS stuck, broken image upload). *(Fix before release)*
- **S3 — Medium**: Partial failure or UX bug with workaround (e.g. toast never auto-hides, missing `next` redirect, 30-char email cap). *(Fix in sprint)*
- **S4 — Low / Cosmetic**: Typos, alignment issues, console warnings on non-critical pages. *(Backlog)*

---

## 8. Suggested Manual QA Schedule (5-Day Cycle)
| Day | Focus Area | Deliverables |
|---|---|---|
| Day 1 | Environment setup, Smoke check, Public pages, Menu & Cart | Smoke sheet + `TC-PUB`, `TC-ORD` results |
| Day 2 | Auth, Signup validation, RBAC isolation, Cashier POS | `TC-AUTH`, `TC-CSH` results |
| Day 3 | QR Payment E2E (multi-window Customer + Cashier), Kitchen KDS | `TC-PAY`, `TC-KDS` results |
| Day 4 | Admin CRUD, File uploads, Reports, Security & Responsive UI | `TC-ADM`, `TC-SEC`, `TC-UI` results |
| Day 5 | Bug retests, Regression pass, Final Go/No-Go Sign-Off | Updated `04_DEFECTS_AND_FINDINGS.md` + `05_EXECUTION_TEMPLATES.md` |
