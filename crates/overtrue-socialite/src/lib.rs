//! Framework-agnostic OAuth helpers and user mapping shared by Overtrue Socialite drivers.

#![deny(missing_docs)]

mod error;
mod oauth;
mod user;

pub use error::Error;
pub use oauth::{AuthorizeOptions, ScopeMode, build_authorize_url, wechat_scope_for_mode};
pub use user::{MappedUser, map_wechat_base_token, map_wechat_profile};
