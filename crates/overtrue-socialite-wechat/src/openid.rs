use std::sync::{Arc, Mutex};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::auth::social::{Error, Tokens};
use serde_json::Value;

/// Stores `openid` values keyed by access token between token exchange and [`super::WeChatDriver::user`].
///
/// Laravel Rust `0.1.x` does not surface WeChat's `openid` field from the token response.
/// Until the framework forwards provider-specific token fields, call [`record_wechat_token_response`]
/// from application code that can see the raw token JSON (see workspace README).
#[derive(Debug, Default, Clone)]
pub struct OpenIdBridge(Arc<Mutex<std::collections::HashMap<String, String>>>);

impl OpenIdBridge {
    /// Creates an empty bridge.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Remembers `openid` for a given `access_token` until [`Self::take`] consumes it.
    pub fn remember(&self, access_token: impl Into<String>, openid: impl Into<String>) {
        self.0
            .lock()
            .expect("openid bridge mutex")
            .insert(access_token.into(), openid.into());
    }

    /// Takes a stored `openid` for `access_token`, if any.
    pub fn take(&self, access_token: &str) -> Option<String> {
        self.0
            .lock()
            .expect("openid bridge mutex")
            .remove(access_token)
    }
}

/// Records `openid` from a WeChat token JSON body (`access_token` + `openid` keys).
#[allow(dead_code)] // public API; apps call after custom token handling
pub fn record_wechat_token_response(bridge: &OpenIdBridge, body: &Value) {
    let (Some(access_token), Some(openid)) = (
        body.get("access_token").and_then(Value::as_str),
        body.get("openid").and_then(Value::as_str),
    ) else {
        return;
    };

    bridge.remember(access_token, openid);
}

/// Resolves WeChat `openid` from Laravel [`Tokens`].
///
/// 1. Optional bridge populated during token handling (see README).
/// 2. Non-standard `openid` claim inside `id_token` (used in tests).
pub fn resolve_openid(tokens: &Tokens<'_>, bridge: &OpenIdBridge) -> Result<String, Error> {
    if let Some(openid) = bridge.take(tokens.access_token()) {
        return Ok(openid);
    }

    if let Ok(claims) = tokens.id_token()
        && let Some(openid) = claims.get("openid").and_then(Value::as_str)
    {
        return Ok(openid.to_owned());
    }

    Err(Error::Provider(
        "WeChat login needs `openid` from the token response. \
         laravel-rust 0.1.x does not forward provider-specific token fields yet; \
         use OpenIdBridge (documented in overtrue-laravel-socialite) or an upstream framework fix."
            .to_owned(),
    ))
}

/// Builds a minimal unsigned JWT-style `id_token` for tests (Laravel validates `aud` only).
#[must_use]
#[allow(dead_code)] // re-exported by `overtrue-laravel-socialite` for integration tests
pub fn test_id_token(client_id: &str, openid: &str) -> String {
    let header = URL_SAFE_NO_PAD.encode(r#"{"alg":"none"}"#);
    let payload = URL_SAFE_NO_PAD.encode(
        serde_json::json!({
            "aud": client_id,
            "openid": openid,
        })
        .to_string(),
    );
    format!("{header}.{payload}.test")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_remembers_and_takes_once() {
        let bridge = OpenIdBridge::new();
        bridge.remember("access", "openid-1");
        assert_eq!(bridge.take("access").as_deref(), Some("openid-1"));
        assert!(bridge.take("access").is_none());
    }

    #[test]
    fn records_from_token_json() {
        let bridge = OpenIdBridge::new();
        record_wechat_token_response(
            &bridge,
            &serde_json::json!({
                "access_token": "at",
                "openid": "oid",
            }),
        );
        assert_eq!(bridge.take("at").as_deref(), Some("oid"));
    }
}
