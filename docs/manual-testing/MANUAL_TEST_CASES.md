# Quick-Cafe-Canteen — Manual Test Cases

Mark **Status** as `PASS` or `FAIL` while testing.

## A. Public Pages & Menu

| ID | Test Case | Steps | Expected Result | Status |
|---|---|---|---|---|
| TC-01 | Open Home page | Open `/` and `/home` | Hero banner, logo, navbar, and "Explore Menu" button load properly. | |
| TC-02 | Open About page | Click **About** in navbar | "About Quick Cafe" and "Our Features" sections display cleanly. | |
| TC-03 | View Menu items | Open `/menu` | All 18 active items show with photo, name, `Rs.` price, and **Order** button. | |
| TC-04 | Filter by category | Click Breakfast, Lunch, Beverage tabs | Only items belonging to each category appear. | |
| TC-05 | Search menu items | Type `momo`, then clear search | Only matching item stays visible; clearing shows all items again. | |
| TC-06 | Invalid URL | Open `/wrong-page` | Returns 404 Not Found (no crash/traceback). | |

## B. Customer Order & QR Payment

| ID | Test Case | Steps | Expected Result | Status |
|---|---|---|---|---|
| TC-07 | Empty cart message | Open `/order` with empty cart | Shows "Your order list is empty." and "Browse Menu" link. | |
| TC-08 | Add item to cart | Click **Order** on Samosa twice, open `/order` | Shows `Samosa`, `Rs. 60.00 × 2`, total `Rs. 120.00`. | |
| TC-09 | Place order | Enter customer name and click **Place Token Order** | Goes to `/payment` showing customer name and exact total. | |
| TC-10 | QR button stays hidden until ref typed | Click "Pay by QR scan instead", type `AB`, then `TXN123` | Button hidden for `< 4` chars; appears once valid ID is typed. | |
| TC-11 | Submit QR payment | Enter unique ID `TXN-001` and submit | Shows "Waiting for verification" spinner. **No token yet.** Cart clears. | |
| TC-12 | Block duplicate ref ID | Place another order using `TXN-001` again | Rejected with "That transaction ID has already been used." | |
| TC-13 | Invalid token lookup | Open `/digital_token/TKN-0000` | Redirects home with "Token not found." message. | |

## C. Signup, Login & Access Control

| ID | Test Case | Steps | Expected Result | Status |
|---|---|---|---|---|
| TC-14 | Signup hides Admin role | Open `/signup` dropdown | Only **Cashier** and **Staff** appear (no Admin). | |
| TC-15 | Signup validation | Try short password (`12345`), mismatch, and duplicate email | Each shows the proper error message and blocks signup. | |
| TC-16 | Valid signup & login | Sign up as Staff (`s1@qa.test`), then log in | Redirects to `/staff` dashboard. | |
| TC-17 | Invalid login | Enter wrong password on `/login` | Shows "Invalid email or password." | |
| TC-18 | Guest blocked from dashboards | Log out and open `/admin`, `/cashier`, `/staff` | Redirected to `/login`. | |
| TC-19 | Role separation | As Cashier open `/admin`; as Staff open `/cashier` | Access denied and redirected to `/login`. | |

## D. Cashier Counter & Kitchen Staff

| ID | Test Case | Steps | Expected Result | Status |
|---|---|---|---|---|
| TC-20 | Cashier walk-in Cash order | Enter `CSIT-101`, add 2 items, choose Cash, submit | Flash shows `Token TKN-XXXX issued ... (Cash)`. | |
| TC-21 | Cashier approve QR payment | Click **Approve** on customer's pending `TXN-001` | Customer status page redirects to `/digital_token/TKN-XXXX`. | |
| TC-22 | Cashier reject QR payment | Click **Reject** on a pending QR request | Customer status page shows "Payment rejected" (no token). | |
| TC-23 | Verify & serve token | In `#verify`, search valid `TKN-XXXX`, click **Mark as Served** | Changes from **Valid** to **Already Served**. | |
| TC-24 | Kitchen status workflow | As Staff click **Start Preparing** → **Mark Ready** → **Handed Over** | Card moves across statuses and appears in **Completed Orders**. | |

## E. Admin Dashboard

| ID | Test Case | Steps | Expected Result | Status |
|---|---|---|---|---|
| TC-25 | Admin menu management | Log in as Admin → add item with photo → toggle Out of Stock → delete | Changes reflect immediately on `/admin` and public `/menu`. | |

## F. Visual & Browser UI Checks

| ID | Test Case | Steps | Expected Result | Status |
|---|---|---|---|---|
| TC-26 | Responsive mobile layout | Open Chrome DevTools → toggle mobile view (`390×844`) → check `/home`, `/menu`, `/order` | Navbar collapses to menu icon; cards stack cleanly with no cut-off content. | |
| TC-27 | Browser console check | Open DevTools Console on `/home`, `/menu`, `/order` | Note any JS errors *(known issue: `main.js` throws `TypeError` calling `switchRole('admin')`)*. | |
| TC-28 | Cross-browser check | Open `/menu` and submit a QR order in both Chrome and Edge | Layout and buttons behave consistently in both browsers. | |

---

## Quick Sign-Off
- **Tester Name**: _______________________
- **Date**: _______________________
- **Result**: `___ / 28 Passed`  |  **Notes**: ______________________________________
