# Quick-Cafe-Canteen — Code Audit Defects & QA Findings Report

All defects below were discovered by inspecting the actual `Quick-Cafe-Canteen` repository (`git show HEAD:run.py`, `templates/*`, `static/js/main.js`, and `instance/quick_cafe.db`).

| ID | Severity | Area | File / Location | Status |
|---|---|---|---|---|
| DEF-000 | **S1 Blocker** | Repo / Startup | `Quick-Cafe-Canteen/run.py` | **OPEN** |
| DEF-001 | S3 Medium | Auth Redirect | `templates/login.html` | **OPEN** |
| DEF-002 | S2 High | Missing Template | `templates/esewa_redirect.html` & `templates/dashboard.html` | **OPEN** |
| DEF-003 | S3 Medium | Toast UX / HTML | `templates/base.html` | **OPEN** |
| DEF-004 | S2 High | Security (CSRF) | All POST routes in `run.py` | **OPEN** |
| DEF-005 | S3 Medium | Console JS Error | `static/js/main.js` | **OPEN** |
| DEF-006 | S3 Medium | Data Model Limit | `run.py` (`User.email = db.String(30)`) | **OPEN** |
| DEF-007 | S3 Medium | Cart UX Gap | `templates/order.html` | **OPEN** |
| DEF-008 | S2 High | Payment Logic | `run.py` (`cashier_approve_payment`) | **OPEN** |
| DEF-009 | S4 Low | Placeholder Link | `templates/login.html` (`Forgot Password?`) | **OPEN** |
| DEF-010 | S3 Medium | Security / HTTP | `run.py` (`add_to_order`, `update_order` use GET; `debug=True`) | **OPEN** |
| DEF-011 | S4 Low | Security Hygiene | `run.py` (default `EPAYTEST` secret + repo contains `instance/secret_key.txt`) | **OPEN** |

---

### DEF-000 — `run.py` is deleted in the working tree (S1 Blocker)
- **Evidence**: `git status` reports `deleted: run.py` (and `deleted: .vscode/settings.json`). The file still exists in `HEAD`.
- **Impact**: Application cannot start; blocks all manual and automated testing.
- **Fix**: Restore immediately with:
  ```powershell
  git -C "C:\Users\princ\Desktop\Quick-Cafe-Canteen\Quick-Cafe-Canteen" restore run.py
  ```

### DEF-001 — `next` redirect parameter dropped on login POST (S3 Medium)
- **Location**: `templates/login.html` (lines 17–44)
- **Details**: `run.py` passes `next=nxt` to `login.html` and reads `request.form.get('next')` on POST, **but the form never renders `<input type="hidden" name="next" value="{{ next or '' }}">`**.
- **Impact**: If an unauthenticated user visits `/staff` or `/cashier`, gets sent to `/login?next=/staff`, and logs in, `nxt` is lost.
- **Recommended Fix**: Add `<input type="hidden" name="next" value="{{ next or '' }}">` inside the `<form>` in `templates/login.html`.
- **Automated Check**: `02_auth_and_rbac.rs::regression_check_login_template_preserves_next_parameter`.

### DEF-002 — Missing templates `esewa_redirect.html` and `dashboard.html` (S2 High)
- **Location**: `run.py` calls `render_template('esewa_redirect.html', ...)` in `/esewa/start` and `render_template('dashboard.html')` in `/dashboard`. Neither file exists in `templates/`.
- **Impact**: HTTP 500 `TemplateNotFound` if either route is reached directly.
- **Recommended Fix**: Add both templates (or remove dead routes / redirect `/dashboard` to `home_for(current_user())`).
- **Automated Check**: `07_security_and_esewa.rs::security_audit_csrf_and_esewa_template_presence`.

### DEF-003 — Duplicate `<body>` tags & broken toast auto-hide JS (S3 Medium)
- **Location**: `templates/base.html` (lines 52–54 and 65–99)
- **Details**:
  1. `<body>` appears twice back-to-back.
  2. Toast elements are rendered with `id="alert-box-{{ loop.index }}"`, but the auto-hide JavaScript searches for `document.getElementById('custom-toast')`.
- **Impact**: Flash toasts never auto-dismiss after 3 seconds; invalid HTML DOM.
- **Recommended Fix**: Remove the duplicate `<body>` tag and target `.custom-alert-box` with `querySelectorAll`.

### DEF-004 — Missing CSRF protection on all state-changing POST forms (S2 High)
- **Location**: App-wide (`login`, `signup`, `place_order`, `confirm_payment`, `/admin/*`, `/cashier/*`, `/staff/*`).
- **Impact**: Cross-site request forgery can delete menu items, delete staff users, approve fake payments, or create orders if an Admin/Cashier visits a malicious page while logged in.
- **Recommended Fix**: Add `Flask-WTF` `CSRFProtect(app)` and include `{{ csrf_token() }}` hidden fields in every POST form.
- **Automated Check**: `07_security_and_esewa.rs::security_audit_csrf_and_esewa_template_presence`.

### DEF-005 — `static/js/main.js` throws runtime `TypeError` on public pages (S3 Medium)
- **Location**: `static/js/main.js` (lines 54–56)
- **Details**: `DOMContentLoaded` unconditionally calls `switchRole('admin')`, which runs `document.getElementById('admin-view').classList.add('active')`. No template extending `base.html` contains `#admin-view`.
- **Impact**: Uncaught JS exception in browser console on every page load (`home`, `menu`, `order`, `login`, `signup`, `about`, `payment`).
- **Recommended Fix**: Guard with `if (document.getElementById('admin-view')) { switchRole('admin'); }` or remove unused script from `base.html`.

### DEF-006 — `User.email` column capped at 30 characters (S3 Medium)
- **Location**: `run.py` (`User.email = db.Column(db.String(30), ...)` and `/signup` check `len(email) > 30`)
- **Impact**: Rejects valid real-world student/college emails (e.g. `first.last.2026@college.edu.np`).
- **Recommended Fix**: Expand column to `VARCHAR(120)` and update validation rule.

### DEF-007 — Customer `/order` page lacks quantity `+` / `-` / remove controls (S3 Medium)
- **Location**: `templates/order.html`
- **Details**: The backend route `/update_order?item_name=...&change=...` exists and works, but `order.html` renders no buttons calling it.
- **Impact**: Customers who click "Order" by mistake cannot reduce quantity or remove an item without manually typing a URL or clearing browser cookies.
- **Recommended Fix**: Add `-`, `+`, and `Remove` links next to each line item pointing to `url_for('update_order', ...)`.

### DEF-008 — `cashier_approve_payment` skips item availability check (S2 High)
- **Location**: `run.py` (`cashier_approve_payment`)
- **Details**: Unlike `cashier_create_order` and `confirm_payment`, approval creates orders directly from `req.items_json` without checking whether any item became `Out of Stock` or soft-deleted while payment was pending.
- **Recommended Fix**: Re-verify menu availability before approving (or show a warning banner to Cashier so they can refund/reject).

### DEF-009 — Unimplemented "Forgot Password?" link (S4 Low)
- **Location**: `templates/login.html` (`<a href="#">Forgot Password?</a>`)
- **Impact**: Dead link hurts user trust. Either implement password reset flow or clarify "Contact Admin to reset password".

### DEF-010 — State mutation via HTTP GET & `debug=True` enabled (S3 Medium)
- **Location**: `run.py` (`/add_to_order`, `/update_order`, `/logout`, `app.run(debug=True)`)
- **Impact**: Browser link prefetching or accidental refreshes on `/add_to_order` duplicate cart items; running `debug=True` in production exposes the Werkzeug interactive debugger (RCE risk).
- **Recommended Fix**: Convert cart mutations to `POST` forms; read `debug` from env (`FLASK_DEBUG=0` in prod).

### DEF-011 — `instance/secret_key.txt` & `instance/quick_cafe.db` committed to Git (S4 Low)
- **Location**: Git commit history (`git log --stat` showed both files tracked in repo).
- **Impact**: Secret key committed to git enables session cookie forgery by anyone with repo access.
- **Recommended Fix**: Add `instance/` and `error.log` to `.gitignore`, rotate `secret_key.txt`, and use environment variables in production.
