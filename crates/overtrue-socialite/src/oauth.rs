use url::Url;

use crate::Error;

/// Website QR login (`snsapi_login`) or in-WeChat OAuth (`snsapi_userinfo` / `snsapi_base`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScopeMode {
    /// Open Platform website login (`qrconnect`).
    #[default]
    Website,
    /// OAuth inside the WeChat client (`oauth2/authorize`).
    MpOAuth,
}

/// Parameters for building a WeChat-style authorization URL (PHP Socialite `WeChat.php`).
#[derive(Debug, Clone)]
pub struct AuthorizeOptions {
    /// WeChat `appid` (same value as `WECHAT_CLIENT_ID` in Laravel Rust).
    pub app_id: String,
    /// Callback URL registered with WeChat.
    pub redirect_uri: String,
    /// OAuth scopes requested at WeChat.
    pub scopes: Vec<String>,
    /// CSRF `state` value.
    pub state: String,
    /// When set, use open-platform third-party component authorization.
    pub component_app_id: Option<String>,
    /// Extra query parameters merged into the authorize URL.
    pub parameters: Vec<(String, String)>,
    /// Whether this is website (`qrconnect`) or in-app OAuth.
    pub mode: ScopeMode,
}

/// Builds the WeChat authorization URL, including the `#wechat_redirect` fragment.
///
/// Host frameworks may add their own query parameters on redirect; see the workspace README for
/// how this maps onto Laravel Rust `0.1.x` social login.
pub fn build_authorize_url(options: &AuthorizeOptions) -> Result<String, Error> {
    let path = match options.mode {
        ScopeMode::Website if options.scopes.iter().any(|s| s == "snsapi_login") => "qrconnect",
        ScopeMode::Website => "qrconnect",
        ScopeMode::MpOAuth => "oauth2/authorize",
    };

    let base = format!("https://open.weixin.qq.com/connect/{path}");
    let mut url = Url::parse(&base).map_err(|error| Error::Url(error.to_string()))?;

    {
        let mut query = url.query_pairs_mut();
        query.append_pair("appid", &options.app_id);
        query.append_pair("redirect_uri", &options.redirect_uri);
        query.append_pair("response_type", "code");
        query.append_pair("scope", &format_scopes(&options.scopes));
        query.append_pair("state", &options.state);
        query.append_pair("connect_redirect", "1");

        if let Some(component_app_id) = &options.component_app_id {
            query.append_pair("component_appid", component_app_id);
        }

        for (key, value) in &options.parameters {
            query.append_pair(key, value);
        }
    }

    Ok(format!("{}#wechat_redirect", url))
}

fn format_scopes(scopes: &[String]) -> String {
    scopes.join(",")
}

/// Default OAuth scopes for a [`ScopeMode`], matching overtrue/socialite WeChat 4.x.
#[must_use]
pub fn wechat_scope_for_mode(mode: ScopeMode, component: bool) -> Vec<String> {
    if component {
        return vec!["snsapi_base".to_owned()];
    }

    match mode {
        ScopeMode::Website => vec!["snsapi_login".to_owned()],
        ScopeMode::MpOAuth => vec!["snsapi_userinfo".to_owned()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn website_authorize_url_matches_socialite_shape() {
        let url = build_authorize_url(&AuthorizeOptions {
            app_id: "wx_app".to_owned(),
            redirect_uri: "https://example.com/auth/wechat/callback".to_owned(),
            scopes: vec!["snsapi_login".to_owned()],
            state: "random".to_owned(),
            component_app_id: None,
            parameters: vec![],
            mode: ScopeMode::Website,
        })
        .unwrap();

        assert!(url.starts_with("https://open.weixin.qq.com/connect/qrconnect?"));
        assert!(url.contains("appid=wx_app"));
        assert!(url.contains("scope=snsapi_login"));
        assert!(url.ends_with("#wechat_redirect"));
    }
}
