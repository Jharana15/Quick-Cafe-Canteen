# Quick-Cafe-Canteen — Manual Test Plan (College Minor Project)

## 1. Objective
To test that **Quick-Cafe-Canteen** works properly for all 4 user roles (**Customer**, **Cashier**, **Kitchen Staff**, and **Admin**) before project submission and demo.

## 2. Scope (What We Test)
- **Customer**: Home page, Menu browsing/search/categories, Cart, Order placement, QR payment request, Digital Token page.
- **Cashier**: Walk-in order creation, QR payment Approve/Reject, Token verification & marking as served.
- **Kitchen Staff**: Viewing active orders and updating status (`Pending → Preparing → Ready → Completed`).
- **Admin**: Dashboard stats, Add/Edit/Toggle/Delete menu items, Viewing/Removing staff users.
- **Authentication & Access Control**: Signup validation, Login/Logout, blocking unauthorized access.

*(Out of scope: real live eSewa money transactions and heavy load testing.)*

## 3. Test Environment
- **OS**: Windows 10/11
- **Backend**: Python (Flask + SQLAlchemy + SQLite)
- **URL**: `http://127.0.0.1:5000`
- **Browsers**: Google Chrome / Microsoft Edge
- **Companion Automation**: `qa-automation/` (12 simple Rust tests)

## 4. Setup Before Testing
1. Restore `run.py` if deleted: `git restore run.py`.
2. Make a copy of `instance/quick_cafe.db` so test data can be undone after demo.
3. Start the server with an admin password:
   ```powershell
   $env:ADMIN_PASSWORD = "Admin123!"
   C:\Users\princ\Desktop\Quick-Cafe-Canteen\venv\Scripts\python.exe run.py
   ```
4. Open `http://127.0.0.1:5000` in Chrome/Edge.

## 5. Pass / Fail Criteria
- **Pass**: Actual result matches expected result with no crash/error.
- **Project Ready for Demo**: All 25 manual test cases executed, all critical flows pass, and Rust tests pass (`cargo test -- --test-threads=1`).

## 6. Known Issues Found During Review
| # | Issue | File | Note |
|---|---|---|---|
| 1 | `run.py` deleted in working tree | `run.py` | Run `git restore run.py` before starting |
| 2 | `esewa_redirect.html` and `dashboard.html` missing | `templates/` | eSewa button is already disabled in UI |
| 3 | Login form drops `next` redirect parameter | `templates/login.html` | Add hidden `name="next"` input |
| 4 | Toast messages do not auto-hide | `templates/base.html` | JS checks `#custom-toast` instead of `#alert-box-*` |
| 5 | `/order` page has no `+` / `-` buttons | `templates/order.html` | Backend `/update_order` exists |
| 6 | Email length limited to 30 chars | `run.py` | Use short test emails like `test1@qa.test` |
| 7 | `main.js` throws console error on public pages | `static/js/main.js` | Calls `switchRole('admin')` without checking element exists |
| 8 | No CSRF protection on POST forms | `run.py` | Recommended improvement for future work |
