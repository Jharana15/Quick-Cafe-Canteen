use thirtyfour::prelude::*;

use crate::config::TestConfig;
use crate::selectors::{css, routes};

pub struct MenuPage<'a> {
    pub driver: &'a WebDriver,
    pub config: &'a TestConfig,
}

impl<'a> MenuPage<'a> {
    pub async fn open(&self) -> WebDriverResult<()> {
        self.driver.goto(self.config.url(routes::MENU)).await
    }

    pub async fn search(&self, query: &str) -> WebDriverResult<()> {
        let input = self.driver.find(By::Css(css::SEARCH_INPUT)).await?;
        input.clear().await?;
        input.send_keys(query).await
    }

    pub async fn switch_tab(&self, tab_css: &str) -> WebDriverResult<()> {
        let btn = self.driver.find(By::Css(tab_css)).await?;
        btn.click().await
    }

    pub async fn click_first_available_order(&self) -> WebDriverResult<()> {
        let link = self
            .driver
            .find(By::Css("#pills-all .menu-card-item a.btn.btn-primary"))
            .await?;
        link.click().await
    }
}

pub struct OrderPage<'a> {
    pub driver: &'a WebDriver,
    pub config: &'a TestConfig,
}

impl<'a> OrderPage<'a> {
    pub async fn open(&self) -> WebDriverResult<()> {
        self.driver.goto(self.config.url(routes::ORDER)).await
    }

    pub async fn place_order(&self, customer_name: &str) -> WebDriverResult<()> {
        let input = self.driver.find(By::Css(css::ORDER_CUSTOMER_NAME)).await?;
        input.send_keys(customer_name).await?;
        let btn = self.driver.find(By::Css("form[action='/place_order'] button[type='submit']")).await?;
        btn.click().await
    }
}

pub struct PaymentPage<'a> {
    pub driver: &'a WebDriver,
}

impl<'a> PaymentPage<'a> {
    pub async fn expand_qr(&self) -> WebDriverResult<()> {
        let toggle = self.driver.find(By::Css(css::PAYMENT_QR_TOGGLE)).await?;
        toggle.click().await
    }

    pub async fn ref_input(&self) -> WebDriverResult<WebElement> {
        self.driver.query(By::Css(css::PAYMENT_REF_INPUT)).first().await
    }

    pub async fn submit_btn(&self) -> WebDriverResult<WebElement> {
        self.driver.find(By::Css(css::PAYMENT_SUBMIT_BTN)).await
    }

    pub async fn enter_reference_and_submit(&self, reference: &str) -> WebDriverResult<()> {
        let input = self.ref_input().await?;
        input.send_keys(reference).await?;
        let btn = self.submit_btn().await?;
        btn.wait_until().displayed().await?;
        btn.click().await
    }
}

pub struct LoginPage<'a> {
    pub driver: &'a WebDriver,
    pub config: &'a TestConfig,
}

impl<'a> LoginPage<'a> {
    pub async fn open(&self) -> WebDriverResult<()> {
        self.driver.goto(self.config.url(routes::LOGIN)).await
    }

    pub async fn login(&self, email: &str, password: &str) -> WebDriverResult<()> {
        self.driver.find(By::Css(css::LOGIN_EMAIL)).await?.send_keys(email).await?;
        self.driver
            .find(By::Css(css::LOGIN_PASSWORD))
            .await?
            .send_keys(password)
            .await?;
        self.driver.find(By::Css("button[type='submit']")).await?.click().await
    }
}

pub struct CashierPage<'a> {
    pub driver: &'a WebDriver,
    pub config: &'a TestConfig,
}

impl<'a> CashierPage<'a> {
    pub async fn open(&self) -> WebDriverResult<()> {
        self.driver.goto(self.config.url(routes::CASHIER)).await
    }

    pub async fn create_walkin_cash_order(&self, customer: &str, qty: &str) -> WebDriverResult<()> {
        self.driver
            .find(By::Css(css::CASHIER_CUSTOMER_INPUT))
            .await?
            .send_keys(customer)
            .await?;
        let qty_el = self.driver.find(By::Css(css::CASHIER_QTY_INPUT)).await?;
        qty_el.clear().await?;
        qty_el.send_keys(qty).await?;
        self.driver.find(By::Css(css::CASHIER_ADD_BTN)).await?.click().await?;
        let submit = self.driver.find(By::Css(css::CASHIER_SUBMIT_BTN)).await?;
        submit.wait_until().enabled().await?;
        submit.click().await
    }
}
