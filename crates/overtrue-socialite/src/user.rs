use serde_json::{Value, json};

use crate::Error;

/// A provider user normalized before mapping onto [`laravel::auth::social::Profile`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MappedUser {
    /// Provider-specific user id (WeChat `openid`).
    pub id: String,
    /// Display name when available.
    pub name: Option<String>,
    /// Nickname / handle when available.
    pub nickname: Option<String>,
    /// Avatar URL when available.
    pub avatar: Option<String>,
    /// WeChat has no email on this OAuth flow; always `None` here.
    pub email: Option<String>,
    /// Unmodified provider payload (or a subset).
    pub raw: Value,
}

/// Maps a WeChat `/sns/userinfo` JSON object to [`MappedUser`], following PHP Socialite 4.x.
///
/// # Errors
///
/// Returns [`Error::ProviderApi`] when `errcode` is present and non-zero, or
/// [`Error::MissingField`] when `openid` is absent.
pub fn map_wechat_profile(body: &Value) -> Result<MappedUser, Error> {
    if let Some(code) = body.get("errcode").and_then(Value::as_i64)
        && code != 0
    {
        let message = body
            .get("errmsg")
            .and_then(Value::as_str)
            .unwrap_or("unknown error")
            .to_owned();
        return Err(Error::ProviderApi { code, message });
    }

    let openid = body
        .get("openid")
        .and_then(Value::as_str)
        .ok_or(Error::MissingField { field: "openid" })?;

    let nickname = body
        .get("nickname")
        .and_then(Value::as_str)
        .map(str::to_owned);

    Ok(MappedUser {
        id: openid.to_owned(),
        name: nickname.clone(),
        nickname,
        avatar: body
            .get("headimgurl")
            .and_then(Value::as_str)
            .map(str::to_owned),
        email: None,
        raw: body.clone(),
    })
}

/// Builds a minimal WeChat user from an `snsapi_base` token response (openid only).
#[must_use]
pub fn map_wechat_base_token(token: &Value) -> MappedUser {
    let openid = token
        .get("openid")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();

    MappedUser {
        id: openid.clone(),
        name: None,
        nickname: None,
        avatar: None,
        email: None,
        raw: json!({ "openid": openid }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_userinfo_payload() {
        let body = json!({
            "openid": "oABCD",
            "nickname": "Taylor",
            "headimgurl": "https://wx.qlogo.cn/mmopen/1",
        });

        let user = map_wechat_profile(&body).unwrap();
        assert_eq!(user.id, "oABCD");
        assert_eq!(user.name.as_deref(), Some("Taylor"));
        assert_eq!(user.avatar.as_deref(), Some("https://wx.qlogo.cn/mmopen/1"));
    }
}
