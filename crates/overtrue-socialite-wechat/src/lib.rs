//! WeChat login driver for Laravel Rust [`social::Driver`](laravel::auth::social::Driver).

#![deny(missing_docs)]

mod config;
mod driver;
mod openid;

pub use config::WeChatConfig;
pub use driver::WeChatDriver;
pub use openid::{OpenIdBridge, record_wechat_token_response, test_id_token};
