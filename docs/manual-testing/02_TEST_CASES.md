# Quick-Cafe-Canteen — Detailed Manual Test Cases

Legend: **Priority** `P0` = Critical/Blocker, `P1` = High, `P2` = Medium, `P3` = Low | **Status** `[ ]` Pending, `[P]` Pass, `[F]` Fail, `[B]` Blocked, `[S]` Skip

---

## Module 1: Public Pages & Menu (`TC-PUB`)

| ID | Title | Priority | Preconditions | Steps | Test Data | Expected Result | Status |
|---|---|---|---|---|---|---|---|
| TC-PUB-01 | Load Home page via `/` and `/home` | P0 | Server running | 1. Open `/` 2. Open `/home` | — | HTTP 200; hero banner "WELCOME TO Quick Cafe Canteen", full-bleed background image, and "Explore Menu" button render without horizontal scrollbar. | [ ] |
| TC-PUB-02 | Navbar displays expected links & hides search bar outside `/menu` | P1 | On `/home` | 1. Inspect navbar on `/home`, `/about`, `/order` 2. Navigate to `/menu` | — | Logo, Home, Menu, About, Order Items visible on all pages. `#searchInput` appears **only** on `/menu`. | [ ] |
| TC-PUB-03 | About page content renders cleanly | P2 | Server running | 1. Click "About" link | — | HTTP 200; "About Quick Cafe" banner and "Our Features" bullet card displayed without overlap. | [ ] |
| TC-PUB-04 | Menu displays all seeded active items with photos & prices | P0 | 18 seeded items in DB | 1. Open `/menu` 2. Scroll through "All Items" tab | — | All 18 non-deleted items shown with circular image (no broken icons), item name, `Rs. <price>`, and "Order" button (or disabled "Sakiyo" if unavailable). | [ ] |
| TC-PUB-05 | Menu category tabs filter correctly | P1 | On `/menu` | 1. Click "Breakfast" 2. Click "Lunch" 3. Click "Beverage" 4. Click "All Items" | — | Each tab displays only matching category items (e.g., Samosa/MOMO in Breakfast; Biryani/Thakali Set in Lunch; Cappuccino/Coca-Cola in Beverage). | [ ] |
| TC-PUB-06 | Menu live search filters items case-insensitively | P1 | On `/menu` | 1. Type `momo` 2. Type `BIRYANI` 3. Type `zzznope` 4. Clear input | `momo`, `BIRYANI`, `zzznope` | Only matching cards stay visible; clearing restores all cards. *(Check if search works cleanly when on non-All tab.)* | [ ] |
| TC-PUB-07 | Unknown route returns clean 404 | P2 | Server running | 1. Open `/no-such-page` | — | HTTP 404 Not Found; no Python traceback leaked. | [ ] |

---

## Module 2: Authentication, Signup & RBAC (`TC-AUTH`)

| ID | Title | Priority | Preconditions | Steps | Test Data | Expected Result | Status |
|---|---|---|---|---|---|---|---|
| TC-AUTH-01 | Signup dropdown excludes Admin role | P0 | On `/signup` | 1. Open "Select role" dropdown | — | Only `Cashier` and `Staff` appear. `Admin` is never listed. | [ ] |
| TC-AUTH-02 | Valid Staff signup & login | P0 | Fresh email `<= 30` chars | 1. Fill Full Name, Role=`Staff`, Email, Password, Confirm 2. Submit 3. Login | `stf1@qa.test` / `Pass1234!` | Flash "Account created successfully! Please login." Redirects to `/login`. Login lands on `/staff`. | [ ] |
| TC-AUTH-03 | Valid Cashier signup & login | P0 | Fresh email `<= 30` chars | 1. Fill form with Role=`Cashier` 2. Submit 3. Login | `csh1@qa.test` / `Pass1234!` | Redirects to `/login`. Login lands on `/cashier`. | [ ] |
| TC-AUTH-04 | Signup rejects password shorter than 6 chars | P1 | On `/signup` | 1. Enter 5-char password & matching confirm 2. Submit | `12345` | Stays on `/signup`; flash "Password must be at least 6 characters." | [ ] |
| TC-AUTH-05 | Signup rejects mismatched password confirmation | P1 | On `/signup` | 1. Enter different passwords 2. Submit | `Pass1234` / `Pass5678` | Flash "Password and confirm password must be same." | [ ] |
| TC-AUTH-06 | Signup enforces 30-char email max length | P2 | On `/signup` | 1. Enter 35+ char email 2. Submit | `student.long.name@university.edu.np` | Flash "Email is too long (maximum 30 characters)." *(Tracked UX defect DEF-006.)* | [ ] |
| TC-AUTH-07 | Signup rejects duplicate email (case-insensitive) | P1 | `stf1@qa.test` exists | 1. Try signing up with `STF1@QA.TEST` | `STF1@QA.TEST` | Flash "Email already exists. Please choose another." | [ ] |
| TC-AUTH-08 | Signup blocks role_id tampering to Admin | P0 | Inspect role IDs | 1. Intercept POST `/signup` with `role=3` (Admin) | `role=3` | Flash "Please choose a valid role." No Admin user created. | [ ] |
| TC-AUTH-09 | Login rejects invalid password & unknown email | P0 | On `/login` | 1. Submit wrong password 2. Submit unregistered email | `wrongpass` | Flash "Invalid email or password." Remains on `/login`. | [ ] |
| TC-AUTH-10 | Unauthenticated access to dashboards redirects to `/login` | P0 | Logged out | 1. Open `/admin`, `/cashier`, `/staff`, `/dashboard` | — | Each redirects (302) to `/login?next=...` with warning flash. | [ ] |
| TC-AUTH-11 | Cashier cannot access `/admin` or `/staff` | P0 | Logged in as Cashier | 1. Navigate to `/admin` 2. Log back in, navigate to `/staff` | — | Session cleared, redirected to `/login` with role-warning flash. | [ ] |
| TC-AUTH-12 | Staff cannot access `/admin` or `/cashier` | P0 | Logged in as Staff | 1. Navigate to `/admin` 2. Log back in, navigate to `/cashier` | — | Session cleared, redirected to `/login` with role-warning flash. | [ ] |
| TC-AUTH-13 | Admin can access `/admin`, `/cashier`, and `/staff` | P1 | Logged in as Admin | 1. Open `/admin` 2. Open `/cashier` 3. Open `/staff` | Admin creds | All three dashboards return HTTP 200. | [ ] |
| TC-AUTH-14 | Logout clears session & prevents dashboard access | P0 | Logged in | 1. Click Logout 2. Press browser Back / revisit `/cashier` | — | Redirected to `/login`; protected dashboard no longer accessible. | [ ] |
| TC-AUTH-15 | Post-login `next` redirect preservation | P2 | Logged out | 1. Open `/staff` (redirects to `/login?next=/staff`) 2. Login as Staff | Staff creds | Should redirect to `/staff`. *(Currently known DEF-001 — verify hidden input on `login.html`.)* | [ ] |
| TC-AUTH-16 | Open-redirect defense on `/login?next=` | P1 | On `/login` | 1. Visit `/login?next=https://evil.example` 2. Login | Staff creds | Redirects to `/staff`, never to external domain. | [ ] |
| TC-AUTH-17 | "Forgot Password?" link behavior | P3 | On `/login` | 1. Click "Forgot Password?" | — | Currently `href="#"` placeholder (logged in DEF-009). | [ ] |

---

## Module 3: Customer Cart & Ordering (`TC-ORD`)

| ID | Title | Priority | Preconditions | Steps | Test Data | Expected Result | Status |
|---|---|---|---|---|---|---|---|
| TC-ORD-01 | Empty cart state on `/order` | P1 | New browser session | 1. Open `/order` | — | Shows "Your order list is empty." + "Browse Menu" link; no checkout form rendered. | [ ] |
| TC-ORD-02 | Add item from Menu increments cart | P0 | On `/menu` | 1. Click "Order" on Samosa twice | Samosa (Rs. 60) | Toast shows "Samosa has been added to your Order Items." `/order` shows `Rs. 60.00 × 2`, total `Rs. 120.00`. | [ ] |
| TC-ORD-03 | Add multiple distinct items calculates accurate total | P0 | On `/menu` | 1. Add Samosa (60) and MOMO (180) 2. Open `/order` | — | Subtotal = Rs. 240.00, Digital Token Fee = FREE, Total = Rs. 240.00. | [ ] |
| TC-ORD-04 | Update cart quantity via `/update_order` | P1 | Samosa qty=2 in cart | 1. Open `/update_order?item_name=Samosa&change=-1` 2. Repeat once more | `change=-1` | Qty drops to 1, then item removed leaving empty cart. *(Note: UI lacks `+/-` buttons — logged as DEF-007!)* | [ ] |
| TC-ORD-05 | Out-of-stock item cannot be added | P1 | Item toggled Out of Stock by Admin | 1. Check `/menu` button 2. Manually hit `/add_to_order?item_id=<id>` | — | Button disabled with label "Sakiyo". Direct URL shows "This item is not available." | [ ] |
| TC-ORD-06 | Place order requires Customer Name | P1 | Item in cart | 1. Submit empty customer name 2. Fill name & submit | `Sita Gurung` | HTML5 `required` blocks empty submit. Valid submit redirects to `/payment` showing customer name & exact total. | [ ] |
| TC-ORD-07 | Place order rejected if cart is empty | P1 | Empty cart | 1. POST `/place_order` directly | `customer_name=Test` | Flash "Your order is empty!" Redirects to `/order`. | [ ] |
| TC-ORD-08 | Direct `/payment` access without pending order | P1 | No pending order | 1. Open `/payment` | — | Redirects to `/order` with "No pending order found." flash. | [ ] |

---

## Module 4: QR Payment & Customer Token Tracking (`TC-PAY`)

| ID | Title | Priority | Preconditions | Steps | Test Data | Expected Result | Status |
|---|---|---|---|---|---|---|---|
| TC-PAY-01 | eSewa button visibly disabled on `/payment` | P2 | On `/payment` | 1. Inspect eSewa option | — | Button disabled with notice explaining QR scan option is active. | [ ] |
| TC-PAY-02 | QR section expands & shows valid QR image | P0 | On `/payment` | 1. Click "Pay by QR scan instead" | — | Collapse opens cleanly; `static/qr.jpeg` loads (no broken image). | [ ] |
| TC-PAY-03 | "I have paid" button stays hidden until valid ref typed | P1 | QR box expanded | 1. Leave empty 2. Type `AB1` (3 chars) 3. Type `AB12` (4 chars) 4. Type `AB@12` | `AB1`, `AB12`, `AB@12` | Button stays hidden (`d-none`) for empty, 3 chars, and invalid symbols; becomes visible only for valid 4–60 char `[A-Za-z0-9-_ /]`. | [ ] |
| TC-PAY-04 | Valid QR submission creates Pending request (no token yet) | P0 | On `/payment` | 1. Enter unique ref `TXN-2026-001` 2. Click "I have paid" | `TXN-2026-001` | Redirects to `/payment_status/<public_id>`. Spinner + "Waiting for verification" shown. Cart cleared. **No `TKN-XXXX` generated yet.** | [ ] |
| TC-PAY-05 | Duplicate transaction ID blocked (case-insensitive) | P0 | `TXN-2026-001` Pending/Approved | 1. Place new order 2. Enter `txn-2026-001` 3. Submit | `txn-2026-001` | Rejected with flash "That transaction ID has already been used." | [ ] |
| TC-PAY-06 | Auto-refresh transitions Pending page to Digital Token on approval | P0 | Customer on `/payment_status/<id>`, Cashier in window 2 | 1. Cashier clicks Approve 2. Wait ≤ 5 seconds (or refresh) | — | Customer page redirects automatically to `/digital_token/TKN-XXXX` showing item table & total. | [ ] |
| TC-PAY-07 | Rejected payment shows Rejected state & no token | P0 | Customer Pending, Cashier rejects | 1. Cashier clicks Reject 2. Customer refreshes status page | — | Red heading "Payment rejected" + "Please contact the cashier." No token link. | [ ] |
| TC-PAY-08 | Non-existent token & status URLs handled cleanly | P2 | Logged out | 1. Open `/digital_token/TKN-0000` 2. Open `/payment_status/badid` | — | Token redirects home with "Token not found." Status returns HTTP 404. | [ ] |
| TC-PAY-09 | eSewa callback rejects forged/tampered signature | P0 | Server running | 1. Call `/esewa/success?data=<forged_base64>` | Forged HMAC | Rejected with "bad signature"; no token created. | [ ] |

---

## Module 5: Cashier Counter / POS (`TC-CSH`)

| ID | Title | Priority | Preconditions | Steps | Test Data | Expected Result | Status |
|---|---|---|---|---|---|---|---|
| TC-CSH-01 | Cashier KPIs reflect Cash Today, Digital Today & Items Sold | P1 | Logged in as Cashier | 1. Note KPI values 2. Create Cash order (Rs. 180) 3. Create Digital order (Rs. 120) | MOMO, Coca-Cola | Cash Today increases by Rs. 180; Digital/QR Today increases by Rs. 120; Items Sold Today increases by 2. | [ ] |
| TC-CSH-02 | Create walk-in Cash order with scheduled pickup time | P0 | Logged in as Cashier | 1. Enter `CSIT-101` 2. Add 2× Biryani 3. Select Cash 4. Set pickup `12:30` 5. Submit | `CSIT-101`, qty=2, `12:30` | Flash shows `Token TKN-XXXX issued for CSIT-101 - Rs. 720 (Cash)`. Appears in Recently Issued Tokens. | [ ] |
| TC-CSH-03 | Submit button disabled when POS cart empty | P1 | On `/cashier#token` | 1. Observe Submit button before adding items 2. Add item then remove via `×` | — | Submit disabled when empty; re-enables on add; disables again on remove. | [ ] |
| TC-CSH-04 | Backend ignores tampered price in `items_json` | P0 | Intercept POST `/cashier/create_order` | 1. Send `[{"item_id":2,"qty":2,"price":0.01}]` | Samosa (Rs. 60) | Server calculates Rs. 120 using DB price, ignoring `0.01`. | [ ] |
| TC-CSH-05 | Reject invalid quantities (`0`, `-1`, `51`) | P1 | Intercept POST | 1. Submit qty `0`, `-1`, `51` | — | Flash "Invalid order data. Please try again." | [ ] |
| TC-CSH-06 | Pending Payments panel shows customer requests | P0 | Customer submitted QR payment | 1. Open `/cashier#token` | — | Count increments; customer name, total, transaction ID, and itemized list shown with Approve & Reject buttons. | [ ] |
| TC-CSH-07 | Approve pending payment creates token & prevents double-approval | P0 | Pending request visible | 1. Click Approve 2. Replay POST `/approve` | — | Token generated, payment disappears from Pending. Replay shows "That payment was already handled." | [ ] |
| TC-CSH-08 | Verify valid token & mark as Served | P0 | Active token exists | 1. Switch to Verify Digital Token (`#verify`) 2. Search `TKN-XXXX` 3. Click "Mark as Served" | Valid `TKN-XXXX` | Shows "Valid" badge, items, total. After click, changes to "Already Served". | [ ] |
| TC-CSH-09 | Verify invalid token shows not-found alert | P1 | On `#verify` | 1. Search `TKN-0000` | `TKN-0000` | Red alert: "Token TKN-0000 was not found." | [ ] |
| TC-CSH-10 | Transaction History lists latest 50 tokens with clickable links | P2 | Tokens exist | 1. Click "Transaction History" (`#history`) 2. Click a token link | — | Table renders newest-first; clicking token opens `/digital_token/<TKN>` in new tab. | [ ] |

---

## Module 6: Kitchen Display System / Staff (`TC-KDS`)

| ID | Title | Priority | Preconditions | Steps | Test Data | Expected Result | Status |
|---|---|---|---|---|---|---|---|
| TC-KDS-01 | Newly issued token appears as `Pending` on Active Orders | P0 | Token just created by Cashier | 1. Open `/staff` | New `TKN-XXXX` | Card appears under Active Orders with yellow border, `Pending` badge, pickup time, items, and "Start Preparing" button. | [ ] |
| TC-KDS-02 | Full status lifecycle: Pending → Preparing → Ready → Completed | P0 | Pending token on `/staff` | 1. Click "Start Preparing" 2. Click "Mark Ready" 3. Click "Handed Over" | — | Counters update accurately at each step (`Pending`, `Preparing`, `Ready`). Card turns blue → green → leaves Active Orders. | [ ] |
| TC-KDS-03 | Illegal status jump rejected | P1 | Pending token exists | 1. POST `/staff/token/<TKN>/status` with `status=Completed` | `Completed` | Flash "That order was already updated. Screen refreshed." Status remains `Pending`. | [ ] |
| TC-KDS-04 | Completed Orders tab shows handed-over tokens | P1 | Completed token exists | 1. Click "Completed Orders" (`/staff?view=completed`) | — | Token shown with strike-through item list & disabled "Handed Over / Closed" button (latest 20). | [ ] |
| TC-KDS-05 | Active view auto-refreshes every 20 seconds | P2 | On `/staff` | 1. Leave page open > 20s while Cashier issues new token | — | Page reloads automatically and displays new token without manual F5. | [ ] |
| TC-KDS-06 | Completing a token marks it unavailable/served for Cashier | P1 | Token Completed in KDS | 1. Log in as Cashier 2. Verify same token in `#verify` | — | Token displays "Already Served". | [ ] |

---

## Module 7: Admin Dashboard (`TC-ADM`)

| ID | Title | Priority | Preconditions | Steps | Test Data | Expected Result | Status |
|---|---|---|---|---|---|---|---|
| TC-ADM-01 | Dashboard Overview KPIs & sidebar panel switching | P1 | Logged in as Admin | 1. Open `/admin` 2. Click Overview, Manage Menu, Staff & Roles, Sales Reports | — | Only active hash panel visible; page title updates; KPI cards match DB totals. | [ ] |
| TC-ADM-02 | Add new menu item with valid photo | P0 | On `#managemenu` | 1. Click "Add New Item" 2. Enter Name, Price, JPG/PNG/WEBP photo, Category 3. Save | `Masala Tea`, `80`, `tea.png`, `beverage` | Flash added message; item visible in Admin table and public `/menu` Beverage tab. | [ ] |
| TC-ADM-03 | Add menu item rejects invalid file extension | P1 | Add modal open | 1. Upload `.txt` or `.exe` file 2. Submit | `notes.txt` | Flash "Please choose a JPG, PNG or WEBP photo." | [ ] |
| TC-ADM-04 | Add menu item rejects zero/negative price | P1 | Add modal open | 1. Submit price `0` or `-50` (via devtools/HTTP) | `0`, `-50` | Flash "Enter a valid item name and price." | [ ] |
| TC-ADM-05 | Edit menu item without changing photo preserves existing image | P1 | Item exists | 1. Click Edit icon 2. Change name/price/category 3. Leave file blank 4. Update | `Masala Tea Special`, `90` | Updated values persisted; existing image still renders properly. | [ ] |
| TC-ADM-06 | Toggle item availability updates `/menu` immediately | P0 | Item Available | 1. Click green "Available" badge 2. Open `/menu` | — | Admin shows red "Out of Stock"; `/menu` shows disabled "Sakiyo" button. | [ ] |
| TC-ADM-07 | Soft-delete menu item hides it from Admin & Menu | P1 | Test item exists | 1. Click trash icon & confirm dialog | — | Item disappears from `/admin` and `/menu` (soft-deleted `is_deleted=1`, historical orders intact). | [ ] |
| TC-ADM-08 | Admin cannot delete own account | P0 | Logged in as Admin | 1. Check Admin row has "You" (no button) 2. Direct POST `/admin/user/<self_id>/delete` | Own `user_id` | Flash "You cannot remove your own account." | [ ] |
| TC-ADM-09 | Admin soft-deletes Staff user & blocks subsequent login | P1 | Disposable Staff exists | 1. Click user-minus icon & confirm 2. Try logging in as deleted Staff | Staff email | Removed from table; login fails with "Invalid email or password." | [ ] |
| TC-ADM-10 | Sales Reports display Last 7 Days & Top Selling Items | P2 | Orders exist | 1. Open `#sales` | — | Daily sales totals & top 5 items match completed Payment records. | [ ] |

---

## Module 8: Security & UI/Cross-Browser (`TC-SEC`, `TC-UI`)

| ID | Title | Priority | Preconditions | Steps | Test Data | Expected Result | Status |
|---|---|---|---|---|---|---|---|
| TC-SEC-01 | Stored/Reflected XSS in customer name escaped | P0 | Cart has item | 1. Place order with `<script>alert(1)</script>` | `<script>alert(1)</script>` | No alert popup; literal escaped text shown on `/payment`, `/cashier`, `/staff`. | [ ] |
| TC-SEC-02 | SQL injection attempts on login & token search safe | P0 | On `/login` | 1. Enter `' OR '1'='1' --` | SQLi payload | No login bypass, no HTTP 500 or DB error. | [ ] |
| TC-SEC-03 | Sensitive files not exposed over HTTP | P1 | Server running | 1. Request `/instance/secret_key.txt`, `/instance/quick_cafe.db`, `/run.py` | — | All return HTTP 404. | [ ] |
| TC-SEC-04 | Secret key & password hashing verified | P1 | Inspect DB | 1. Inspect `user.password` column in SQLite | — | Passwords stored as `scrypt:`/`pbkdf2:` hashes, never plaintext. | [ ] |
| TC-UI-01 | Toast notifications dismiss manually (and check auto-hide) | P2 | Trigger toast on `/menu` | 1. Click `×` button 2. Trigger another toast and wait 5s | — | Manual close works; **observe DEF-003**: auto-hide currently broken because JS references wrong element ID. | [ ] |
| TC-UI-02 | Browser console clean of JS errors on public pages | P2 | Open DevTools Console | 1. Load `/home`, `/menu`, `/about`, `/order` | — | Should have 0 JS errors. *(Observe DEF-005: `main.js` throws `TypeError` calling `switchRole('admin')`!)* | [ ] |
| TC-UI-03 | Responsive layout on Mobile (`390×844`) | P2 | Chrome DevTools device toolbar | 1. Check `/home`, `/menu`, `/order`, `/payment`, `/login` | `390×844` | Cards stack cleanly; navbar collapses to hamburger; forms readable without clipping. | [ ] |
| TC-UI-04 | Cross-browser check (Chrome & Edge) | P2 | Both browsers installed | 1. Run Customer QR flow + Cashier approval on Edge | — | Identical layout and functional behavior to Chrome. | [ ] |
