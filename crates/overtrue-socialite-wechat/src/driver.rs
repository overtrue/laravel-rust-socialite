use laravel::auth::social::{Driver, Error, Profile, Tokens};
use laravel::config::Config;
use laravel::http::client;
use overtrue_socialite::{ScopeMode, map_wechat_base_token, map_wechat_profile};
use serde_json::Value;

use crate::config::WeChatConfig;
use crate::openid::{OpenIdBridge, resolve_openid};

const SNS_BASE: &str = "https://api.weixin.qq.com/sns";

/// WeChat website and open-platform driver for [`laravel::auth::social`].
#[derive(Debug, Clone)]
pub struct WeChatDriver {
    config: WeChatConfig,
    bridge: OpenIdBridge,
}

impl WeChatDriver {
    /// Builds a driver from the application [`Config`].
    #[must_use]
    pub fn from_config(config: &Config) -> Self {
        Self {
            config: config.section::<WeChatConfig>().clone(),
            bridge: OpenIdBridge::new(),
        }
    }

    /// Builds a driver with an explicit [`WeChatConfig`] (tests and manual registration).
    #[must_use]
    pub fn new(config: WeChatConfig) -> Self {
        Self {
            config,
            bridge: OpenIdBridge::new(),
        }
    }

    /// Shared [`OpenIdBridge`] for recording `openid` after token exchange.
    #[must_use]
    pub fn openid_bridge(&self) -> &OpenIdBridge {
        &self.bridge
    }
}

impl Driver for WeChatDriver {
    fn authorize_url(&self) -> String {
        match self.config.scope_mode() {
            ScopeMode::Website => "https://open.weixin.qq.com/connect/qrconnect".to_owned(),
            ScopeMode::MpOAuth => "https://open.weixin.qq.com/connect/oauth2/authorize".to_owned(),
        }
    }

    fn token_url(&self) -> String {
        if self.config.uses_component() {
            format!("{SNS_BASE}/oauth2/component/access_token")
        } else {
            format!("{SNS_BASE}/oauth2/access_token")
        }
    }

    fn scopes(&self) -> &[&str] {
        if self.config.uses_component() {
            &["snsapi_base"]
        } else if self.config.scope_mode() == ScopeMode::Website {
            &["snsapi_login"]
        } else {
            &["snsapi_userinfo"]
        }
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, Error> {
        let openid = resolve_openid(tokens, &self.bridge)?;

        if self.config.uses_component() {
            return Ok(to_profile(map_wechat_base_token(&Value::Object(
                serde_json::Map::from_iter([("openid".to_owned(), Value::String(openid))]),
            ))));
        }

        let lang = if self.config.with_country_code {
            None
        } else {
            Some(self.config.lang.as_str())
        };

        let request = client::get(format!("{SNS_BASE}/userinfo"));
        let request = if let Some(lang) = lang {
            request.query([
                ("access_token", tokens.access_token()),
                ("openid", openid.as_str()),
                ("lang", lang),
            ])
        } else {
            request.query([
                ("access_token", tokens.access_token()),
                ("openid", openid.as_str()),
            ])
        };

        let body: Value = request
            .accept_json()
            .ensure_successful()
            .await
            .and_then(|response| response.json())
            .map_err(|error| {
                Error::Provider(format!("couldn't fetch WeChat user info: {error}"))
            })?;

        let mapped =
            map_wechat_profile(&body).map_err(|error| Error::Provider(error.to_string()))?;

        Ok(to_profile(mapped))
    }
}

fn to_profile(user: overtrue_socialite::MappedUser) -> Profile {
    Profile {
        id: user.id,
        name: user.name,
        nickname: user.nickname,
        email: None,
        avatar: user.avatar,
        raw: user.raw,
    }
}
