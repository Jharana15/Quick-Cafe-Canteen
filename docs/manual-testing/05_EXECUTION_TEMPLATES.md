# Quick-Cafe-Canteen — Manual Test Execution & Sign-Off Templates

---

## 1. 10-Minute Release Smoke Checklist

Run after every deployment or code change before deeper manual testing:

- [ ] `http://127.0.0.1:5000/` loads hero banner with no broken image.
- [ ] `/menu` shows all active items, category tabs switch cleanly, live search filters.
- [ ] Add item on `/menu` → appears on `/order` with correct price & total.
- [ ] Submit order → `/payment` opens with QR code & hidden "I have paid" button until 4+ char ref entered.
- [ ] Submit QR reference → `/payment_status/<id>` shows "Waiting for verification" (NO token yet).
- [ ] Log in as Cashier → Pending payment appears → Approve → Customer status auto-redirects to `TKN-XXXX`.
- [ ] Log in as Staff → `TKN-XXXX` moves `Pending → Preparing → Ready → Completed`.
- [ ] Log in as Admin → Dashboard KPIs load → toggle menu item availability → reflected on `/menu`.
- [ ] Cashier & Staff cannot open `/admin` (redirected to `/login`).
- [ ] Logout clears session cleanly.

---

## 2. Daily Test Execution Log Template

| Date | Tester | Build / Commit | Suite / Module | Total TCs | Passed | Failed | Blocked | Notes / Linked Defects |
|---|---|---|---|---:|---:|---:|---:|---|
| YYYY-MM-DD | `<name>` | `<git sha>` | `TC-PUB` / `TC-ORD` | 15 | | | | |
| YYYY-MM-DD | `<name>` | `<git sha>` | `TC-AUTH` / `TC-CSH` | 27 | | | | |
| YYYY-MM-DD | `<name>` | `<git sha>` | `TC-PAY` / `TC-KDS` | 15 | | | | |
| YYYY-MM-DD | `<name>` | `<git sha>` | `TC-ADM` / `TC-SEC` / `TC-UI` | 18 | | | | |

---

## 3. Standard Bug Report Template

```markdown
### [DEF-XXX] <Short, specific summary>
- **Severity**: S1 / S2 / S3 / S4
- **Priority**: P0 / P1 / P2 / P3
- **Environment**: OS, Browser + version, App commit/branch, Role
- **URL / Endpoint**: e.g. POST /cashier/create_order
- **Preconditions**: <exact state before reproducing>

#### Steps to Reproduce
1. ...
2. ...
3. ...

#### Expected Result
<what should happen>

#### Actual Result
<what actually happened — include HTTP status, flash message, screenshot/console error>

#### Evidence / Attachments
- Screenshot / video / server log excerpt
```

---

## 4. Release QA Sign-Off Sheet

| Field | Value |
|---|---|
| Release / Version | |
| Git Commit SHA | |
| Automated Rust Suite Result | `___ / ___ passed` (`reports/smoke_report.json`) |
| Manual P0 Pass Rate | `___ %` (Required: 100%) |
| Manual P1 Pass Rate | `___ %` (Required: ≥ 95%) |
| Open S1 (Critical) Defects | `___` (Required: 0) |
| Open S2 (High) Defects | `___` (list IDs / accepted risk) |
| **Recommendation** | `[ ] GO`   `[ ] GO WITH RISKS`   `[ ] NO-GO` |

| Role | Name | Signature | Date |
|---|---|---|---|
| Senior QA Engineer | | | |
| Developer / Maintainer | | | |
| Product Owner / Supervisor | | | |
