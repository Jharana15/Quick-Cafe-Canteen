/// Single source of truth for Quick-Cafe-Canteen routes and HTML selectors.
/// Update here if templates or Flask routes change.
pub mod routes {
    // Public
    pub const ROOT: &str = "/";
    pub const HOME: &str = "/home";
    pub const MENU: &str = "/menu";
    pub const ABOUT: &str = "/about";
    pub const ORDER: &str = "/order";
    pub const ADD_TO_ORDER: &str = "/add_to_order";
    pub const UPDATE_ORDER: &str = "/update_order";
    pub const PLACE_ORDER: &str = "/place_order";
    pub const PAYMENT: &str = "/payment";
    pub const CONFIRM_PAYMENT: &str = "/confirm_payment";
    pub const PAYMENT_STATUS_PREFIX: &str = "/payment_status";
    pub const TOKEN_PREFIX: &str = "/digital_token";

    // eSewa
    pub const ESEWA_START: &str = "/esewa/start";
    pub const ESEWA_SUCCESS: &str = "/esewa/success";
    pub const ESEWA_FAILURE: &str = "/esewa/failure";

    // Auth
    pub const LOGIN: &str = "/login";
    pub const LOGOUT: &str = "/logout";
    pub const SIGNUP: &str = "/signup";
    pub const DASHBOARD: &str = "/dashboard";

    // Admin
    pub const ADMIN: &str = "/admin";
    pub const ADMIN_MENU_ADD: &str = "/admin/menu/add";
    pub fn admin_menu_edit(item_id: i64) -> String {
        format!("/admin/menu/{item_id}/edit")
    }
    pub fn admin_menu_toggle(item_id: i64) -> String {
        format!("/admin/menu/{item_id}/toggle")
    }
    pub fn admin_menu_delete(item_id: i64) -> String {
        format!("/admin/menu/{item_id}/delete")
    }
    pub fn admin_user_delete(user_id: i64) -> String {
        format!("/admin/user/{user_id}/delete")
    }

    // Cashier
    pub const CASHIER: &str = "/cashier";
    pub const CASHIER_CREATE_ORDER: &str = "/cashier/create_order";
    pub fn cashier_serve_token(token: &str) -> String {
        format!("/cashier/token/{token}/serve")
    }
    pub fn cashier_approve_payment(rid: i64) -> String {
        format!("/cashier/payment/{rid}/approve")
    }
    pub fn cashier_reject_payment(rid: i64) -> String {
        format!("/cashier/payment/{rid}/reject")
    }

    // Kitchen Staff
    pub const STAFF: &str = "/staff";
    pub fn staff_update_status(token: &str) -> String {
        format!("/staff/token/{token}/status")
    }
}

pub mod css {
    // Shared flash/toast selectors across base.html & dashboards
    pub const FLASH_TOAST_BOX: &str = ".custom-alert-box span";
    pub const FLASH_ALERT: &str = ".alert";

    // Public navbar & menu
    pub const SEARCH_INPUT: &str = "#searchInput";
    pub const MENU_CARD: &str = "#pills-all .menu-card-item";
    pub const MENU_FOOD_NAME: &str = ".food-name";
    pub const MENU_ORDER_LINK: &str = "a.btn.btn-primary";
    pub const MENU_IMG: &str = "img";
    pub const MENU_TAB_BREAKFAST: &str = "button[data-bs-target='#pills-breakfast']";
    pub const MENU_TAB_LUNCH: &str = "button[data-bs-target='#pills-lunch']";
    pub const MENU_TAB_BEVERAGE: &str = "button[data-bs-target='#pills-beverage']";

    // Auth forms
    pub const LOGIN_EMAIL: &str = "#inputEmail";
    pub const LOGIN_PASSWORD: &str = "#inputPassword";
    pub const LOGIN_HIDDEN_NEXT: &str = "form input[name='next']";
    pub const SIGNUP_ROLE_OPTIONS: &str = "select[name='role'] option";

    // Order & Payment
    pub const ORDER_CUSTOMER_NAME: &str = "input[name='customer_name']";
    pub const PAYMENT_QR_TOGGLE: &str = "button[data-bs-target='#qrBox']";
    pub const PAYMENT_REF_INPUT: &str = "#reference";
    pub const PAYMENT_SUBMIT_BTN: &str = "#paidBtn";

    // Admin
    pub const ADMIN_EDIT_BTN: &str = ".edit-btn";
    pub const ADMIN_MENU_ROWS: &str = "#managemenu tbody tr";
    pub const ADMIN_STAFF_ROWS: &str = "#staffrole tbody tr";

    // Cashier
    pub const CASHIER_APPROVE_FORMS: &str = "form[action*='/cashier/payment/'][action$='/approve']";
    pub const CASHIER_REJECT_FORMS: &str = "form[action*='/cashier/payment/'][action$='/reject']";
    pub const CASHIER_CUSTOMER_INPUT: &str = "input[name='customer']";
    pub const CASHIER_ITEM_SELECT: &str = "#itemSelect";
    pub const CASHIER_QTY_INPUT: &str = "#qtyInput";
    pub const CASHIER_ADD_BTN: &str = "#addBtn";
    pub const CASHIER_SUBMIT_BTN: &str = "#submitBtn";
    pub const CASHIER_VERIFY_INPUT: &str = "input[name='verify']";

    // Staff KDS
    pub const STAFF_CARDS: &str = ".container-fluid .row.g-3 > div .card";
    pub const STAFF_STATUS_FORM: &str = "form[action*='/staff/token/'][action$='/status']";
    pub const STAFF_STATUS_HIDDEN: &str = "input[name='status']";
}
