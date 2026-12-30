use regex::Regex;
use scraper::{Html, Selector};

use crate::models::{
    AdminMenuRow, AdminUserRow, FlashMessage, KitchenCard, MenuItemCard, PendingPaymentView,
    RoleOption,
};
use crate::selectors::css;

fn sel(pattern: &str) -> Selector {
    Selector::parse(pattern).unwrap_or_else(|e| panic!("invalid CSS selector '{pattern}': {e}"))
}

/// Extracts flash messages from both `base.html` toast container (`.custom-alert-box span`)
/// and Bootstrap `.alert` banners used on dashboards/auth pages.
pub fn extract_flash_messages(html: &str) -> Vec<FlashMessage> {
    let doc = Html::parse_document(html);
    let mut out = Vec::new();

    let toast_sel = sel(css::FLASH_TOAST_BOX);
    for el in doc.select(&toast_sel) {
        let text = el.text().collect::<String>().trim().to_string();
        if !text.is_empty() {
            out.push(FlashMessage {
                category: Some("toast".to_string()),
                text,
            });
        }
    }

    let alert_sel = sel(css::FLASH_ALERT);
    for el in doc.select(&alert_sel) {
        let class = el.value().attr("class").unwrap_or("");
        let category = class
            .split_whitespace()
            .find(|c| c.starts_with("alert-") && *c != "alert-dismissible")
            .map(|c| c.trim_start_matches("alert-").to_string());
        let text = el
            .text()
            .collect::<String>()
            .replace('\u{00d7}', "")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if !text.is_empty() && !out.iter().any(|m| m.text == text) {
            out.push(FlashMessage { category, text });
        }
    }

    out
}

pub fn has_flash_containing(html: &str, needle: &str) -> bool {
    let needle_lower = needle.to_lowercase();
    extract_flash_messages(html)
        .iter()
        .any(|m| m.text.to_lowercase().contains(&needle_lower))
}

/// Parses menu cards from the "All Items" tab of `/menu`.
pub fn parse_menu_cards(html: &str) -> Vec<MenuItemCard> {
    let doc = Html::parse_document(html);
    let card_sel = sel(css::MENU_CARD);
    let name_sel = sel(css::MENU_FOOD_NAME);
    let link_sel = sel(css::MENU_ORDER_LINK);
    let img_sel = sel(css::MENU_IMG);
    let id_re = Regex::new(r"item_id=(\d+)").unwrap();
    let price_re = Regex::new(r"Rs\.\s*([0-9,]+(?:\.[0-9]+)?)").unwrap();

    let mut items = Vec::new();
    for card in doc.select(&card_sel) {
        let name_block = card
            .select(&name_sel)
            .next()
            .map(|e| e.text().collect::<String>())
            .unwrap_or_default();
        let name = card
            .select(&sel(".food-name b"))
            .next()
            .map(|e| e.text().collect::<String>().trim().to_string())
            .unwrap_or_default();
        let price = price_re
            .captures(&name_block)
            .and_then(|c| c.get(1))
            .and_then(|m| m.as_str().replace(',', "").parse::<f64>().ok())
            .unwrap_or(0.0);

        let order_href = card
            .select(&link_sel)
            .next()
            .and_then(|a| a.value().attr("href"));
        let item_id = order_href
            .and_then(|h| id_re.captures(h))
            .and_then(|c| c.get(1))
            .and_then(|m| m.as_str().parse::<i64>().ok());
        let is_available = order_href.is_some();
        let image_src = card
            .select(&img_sel)
            .next()
            .and_then(|img| img.value().attr("src"))
            .map(|s| s.to_string());

        items.push(MenuItemCard {
            item_id,
            name,
            price,
            is_available,
            image_src,
        });
    }
    items
}

/// Parses available role `<option>` entries from `/signup`.
pub fn parse_signup_roles(html: &str) -> Vec<RoleOption> {
    let doc = Html::parse_document(html);
    let opt_sel = sel(css::SIGNUP_ROLE_OPTIONS);
    doc.select(&opt_sel)
        .filter_map(|opt| {
            let role_id = opt.value().attr("value")?.trim().to_string();
            if role_id.is_empty() {
                return None;
            }
            let name = opt.text().collect::<String>().trim().to_string();
            Some(RoleOption { role_id, name })
        })
        .collect()
}

/// Parses menu rows from `/admin` (`#managemenu` edit buttons carry canonical data attributes).
pub fn parse_admin_menu_rows(html: &str) -> Vec<AdminMenuRow> {
    let doc = Html::parse_document(html);
    let btn_sel = sel(css::ADMIN_EDIT_BTN);
    doc.select(&btn_sel)
        .filter_map(|b| {
            let item_id = b.value().attr("data-id")?.parse::<i64>().ok()?;
            let name = b.value().attr("data-name")?.to_string();
            let price = b.value().attr("data-price")?.parse::<f64>().ok()?;
            let is_available = b.value().attr("data-available") == Some("1");
            let category = b.value().attr("data-category").unwrap_or("").to_string();
            Some(AdminMenuRow {
                item_id,
                name,
                price,
                is_available,
                category,
            })
        })
        .collect()
}

/// Parses staff/user rows from `/admin` (`#staffrole` table).
pub fn parse_admin_users(html: &str) -> Vec<AdminUserRow> {
    let doc = Html::parse_document(html);
    let row_sel = sel(css::ADMIN_STAFF_ROWS);
    let td_sel = sel("td");
    let mut users = Vec::new();
    for tr in doc.select(&row_sel) {
        let cells: Vec<String> = tr
            .select(&td_sel)
            .map(|td| td.text().collect::<String>().trim().to_string())
            .collect();
        if cells.len() >= 4 {
            if let Ok(user_id) = cells[0].trim_start_matches('#').parse::<i64>() {
                users.push(AdminUserRow {
                    user_id,
                    name: cells[1].clone(),
                    email: cells[2].clone(),
                    role: cells[3].clone(),
                });
            }
        }
    }
    users
}

/// Parses pending payment requests shown in `/cashier`.
pub fn parse_pending_payments(html: &str) -> Vec<PendingPaymentView> {
    let doc = Html::parse_document(html);
    let form_sel = sel(css::CASHIER_APPROVE_FORMS);
    let rid_re = Regex::new(r"/cashier/payment/(\d+)/approve").unwrap();
    let ref_re = Regex::new(r"Transaction ID:\s*([^\n<]+)").unwrap();

    let mut out = Vec::new();
    for form in doc.select(&form_sel) {
        let action = form.value().attr("action").unwrap_or("");
        let request_id = match rid_re
            .captures(action)
            .and_then(|c| c.get(1))
            .and_then(|m| m.as_str().parse::<i64>().ok())
        {
            Some(id) => id,
            None => continue,
        };
        // Walk up 2 levels: <form> -> <div class="d-flex gap-2"> -> row <div class="d-flex justify-content-between ...">
        let container_html = form
            .parent()
            .and_then(|p| p.parent())
            .and_then(scraper::ElementRef::wrap)
            .map(|e| e.inner_html())
            .unwrap_or_default();
        let container_text = Html::parse_fragment(&container_html)
            .root_element()
            .text()
            .collect::<String>();
        let customer = Html::parse_fragment(&container_html)
            .select(&sel("strong"))
            .next()
            .map(|s| s.text().collect::<String>().trim().to_string())
            .unwrap_or_default();
        let reference = ref_re
            .captures(&container_text)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().trim().to_string())
            .unwrap_or_default();

        out.push(PendingPaymentView {
            request_id,
            customer,
            reference,
        });
    }
    out
}

/// Parses active/completed token cards from `/staff`.
pub fn parse_kitchen_cards(html: &str) -> Vec<KitchenCard> {
    let doc = Html::parse_document(html);
    let card_sel = sel(css::STAFF_CARDS);
    let tkn_re = Regex::new(r"(TKN-\d+)").unwrap();

    let mut cards = Vec::new();
    for card in doc.select(&card_sel) {
        let full_text = card.text().collect::<String>();
        let token_number = match tkn_re.captures(&full_text).and_then(|c| c.get(1)) {
            Some(m) => m.as_str().to_string(),
            None => continue,
        };
        let customer = card
            .select(&sel(".card-body .fw-bold"))
            .next()
            .map(|e| e.text().collect::<String>().trim().to_string())
            .unwrap_or_default();
        let status = card
            .select(&sel(".card-body .badge"))
            .next()
            .map(|e| e.text().collect::<String>().trim().to_string())
            .unwrap_or_default();
        let next_status = card
            .select(&sel(css::STAFF_STATUS_HIDDEN))
            .next()
            .and_then(|el| el.value().attr("value"))
            .map(|s| s.to_string());

        cards.push(KitchenCard {
            token_number,
            customer,
            status,
            next_status,
        });
    }
    cards
}

/// Extracts the first `TKN-XXXX` token number appearing in a string or HTML body.
pub fn extract_token_number(text: &str) -> Option<String> {
    let re = Regex::new(r"TKN-\d{4,}").unwrap();
    re.find(text).map(|m| m.as_str().to_string())
}

/// Checks whether `/login` form contains `<input type="hidden" name="next">`.
pub fn login_has_hidden_next_input(html: &str) -> bool {
    let doc = Html::parse_document(html);
    doc.select(&sel(css::LOGIN_HIDDEN_NEXT)).next().is_some()
}

/// Extracts all `<img src="...">` paths on a page.
pub fn extract_image_srcs(html: &str) -> Vec<String> {
    let doc = Html::parse_document(html);
    doc.select(&sel("img"))
        .filter_map(|el| el.value().attr("src").map(|s| s.to_string()))
        .collect()
}

/// Checks if a page contains any CSRF token input field.
pub fn has_csrf_input(html: &str) -> bool {
    let doc = Html::parse_document(html);
    doc.select(&sel("input[name='csrf_token'], input[name='_csrf']"))
        .next()
        .is_some()
}
