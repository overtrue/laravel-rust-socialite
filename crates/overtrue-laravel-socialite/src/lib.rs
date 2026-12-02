//! Laravel Rust helpers for Overtrue Socialite drivers.

#![deny(missing_docs)]

mod config;
mod provider;
mod register;

pub use config::OvertrueSocialiteConfig;
pub use overtrue_socialite_wechat::{
    OpenIdBridge, WeChatConfig, WeChatDriver, record_wechat_token_response, test_id_token,
};
pub use provider::OvertrueSocialiteServiceProvider;
pub use register::{
    extend_wechat, register_wechat_driver, wechat_authorize_parameters, wechat_pending_redirect,
};
