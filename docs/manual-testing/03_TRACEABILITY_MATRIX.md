# Quick-Cafe-Canteen — Requirements & Test Traceability Matrix (RTM)

Maps every application route/requirement to both **Manual Test Cases** (`02_TEST_CASES.md`) and **Rust Automated Tests** (`qa-automation/tests/`).

| Req ID | Feature / Endpoint | Manual Test Cases | Automated Rust Test File & Function | Coverage |
|---|---|---|---|---|
| REQ-01 | Public Home, About, Order empty state (`/`, `/home`, `/about`, `/order`) | `TC-PUB-01`..`03`, `TC-PUB-07`, `TC-ORD-01` | `01_public_smoke.rs` (`public_pages_return_200_and_expected_content`, `unknown_route_returns_404`) + `qa-runner` | Full |
| REQ-02 | Menu catalog, tabs, search bar & images (`/menu`) | `TC-PUB-02`, `TC-PUB-04`..`06` | `01_public_smoke.rs` (`menu_renders_items_tabs_search_and_valid_static_images`, `search_bar_only_rendered_on_menu_page`) + `08_browser_e2e.rs` | Full |
| REQ-03 | Cart add/update/remove (`/add_to_order`, `/update_order`, `/place_order`) | `TC-ORD-02`..`08` | `03_customer_order_qr.rs` (`customer_cart_add_update_remove_and_place_order`, `unavailable_or_nonexistent_item_cannot_be_added`) | Full |
| REQ-04 | QR payment submission & duplicate reference guard (`/payment`, `/confirm_payment`, `/payment_status/<id>`) | `TC-PAY-01`..`08` | `03_customer_order_qr.rs` (`qr_payment_submission_validation_and_duplicate_reference_protection`) + `08_browser_e2e.rs` | Full |
| REQ-05 | eSewa ePay v2 HMAC-SHA256 verification (`/esewa/start`, `/esewa/success`, `/esewa/failure`) | `TC-PAY-09` | `07_security_and_esewa.rs` (`esewa_success_rejects_malformed_unsigned_and_tampered_callbacks`, `security_audit_csrf_and_esewa_template_presence`) | Partial *(blocked by DEF-002)* |
| REQ-06 | Signup validation & privilege escalation defense (`/signup`) | `TC-AUTH-01`..`08` | `02_auth_and_rbac.rs` (`signup_never_exposes_or_accepts_admin_role`, `signup_validation_rules_enforced`) | Full |
| REQ-07 | Login, Logout, `next` redirect & RBAC isolation (`/login`, `/logout`, `/dashboard`) | `TC-AUTH-09`..`17` | `02_auth_and_rbac.rs` (`unauthenticated_users_are_redirected_from_protected_dashboards`, `rbac_matrix_for_cashier_and_staff_isolation`, `login_invalid_credentials_and_logout_flow`, `regression_check_login_template_preserves_next_parameter`) | Full *(DEF-001 tracked)* |
| REQ-08 | Cashier POS walk-in orders & price-tampering resistance (`/cashier`, `/cashier/create_order`) | `TC-CSH-01`..`05` | `04_cashier_workflow.rs` (`cashier_creates_cash_and_digital_orders_and_resists_price_tampering`, `cashier_order_validation_rejects_bad_inputs`) | Full |
| REQ-09 | Cashier payment verification & token serve (`/cashier/payment/<id>/approve\|reject`, `/cashier/token/<t>/serve`) | `TC-CSH-06`..`10` | `04_cashier_workflow.rs` (`cashier_approves_and_rejects_customer_qr_payments_idempotently`) | Full |
| REQ-10 | Kitchen KDS strict state machine (`/staff`, `/staff/token/<t>/status`) | `TC-KDS-01`..`06` | `05_kitchen_staff_kds.rs` (`kitchen_kds_enforces_strict_pending_preparing_ready_completed_flow`, `kitchen_unknown_token_returns_flash_error`) | Full |
| REQ-11 | Admin KPIs, Menu CRUD, photo upload & soft delete (`/admin`, `/admin/menu/*`, `/admin/user/*/delete`) | `TC-ADM-01`..`10` | `06_admin_management.rs` (`admin_dashboard_kpis_and_menu_crud_lifecycle`, `admin_cannot_delete_own_account_and_can_soft_delete_staff`) | Full |
| REQ-12 | Security hardening (XSS, SQLi, open redirect, CSRF) | `TC-SEC-01`..`04` | `07_security_and_esewa.rs` (`login_blocks_external_open_redirects`, `xss_and_sqli_payloads_do_not_execute_or_error_500`, `security_audit_csrf_and_esewa_template_presence`) | Full *(DEF-004 tracked)* |
| REQ-13 | UI/UX, Toast auto-hide, JS console & responsiveness | `TC-UI-01`..`04` | Manual + `08_browser_e2e.rs` | Manual-heavy |

### Coverage Summary
- **Total Requirements Tracked**: 13
- **Total Manual Test Cases**: 75 detailed cases
- **Total Automated Rust Test Binaries**: 8 (`01`–`07` HTTP/DOM/RBAC/Security + `08` optional WebDriver E2E) + `qa-runner` CLI smoke tool
- **Automated Coverage of P0/P1 Functional Routes**: 100% of active routes
