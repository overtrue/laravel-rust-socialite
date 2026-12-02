use laravel::config::Section;
use overtrue_socialite::ScopeMode;

/// WeChat-specific settings (credentials stay on `WECHAT_CLIENT_ID` / `WECHAT_CLIENT_SECRET`).
#[derive(Debug, Clone, Section)]
pub struct WeChatConfig {
    /// `website` (Open Platform QR login) or `mp` (in-WeChat OAuth). Default: `website`.
    #[env("WECHAT_MODE", default = "website")]
    pub mode: String,
    /// Open Platform third-party `component_appid`, when using component mode.
    #[env("WECHAT_COMPONENT_APP_ID", default = "")]
    pub component_app_id: String,
    /// Component access token for token exchange (refresh externally in production).
    #[env("WECHAT_COMPONENT_ACCESS_TOKEN", default = "")]
    pub component_access_token: String,
    /// Language for `/sns/userinfo` (`zh_CN`, `en`, …).
    #[env("WECHAT_LANG", default = "zh_CN")]
    pub lang: String,
    /// When true, do not send `lang` (WeChat returns full region code in nickname).
    #[env("WECHAT_WITH_COUNTRY_CODE", default = false)]
    pub with_country_code: bool,
}

impl WeChatConfig {
    /// Parsed [`ScopeMode`] from [`Self::mode`].
    #[must_use]
    pub fn scope_mode(&self) -> ScopeMode {
        match self.mode.as_str() {
            "mp" | "oauth" | "mp_oauth" => ScopeMode::MpOAuth,
            _ => ScopeMode::Website,
        }
    }

    /// Whether open-platform component credentials are configured.
    #[must_use]
    pub fn uses_component(&self) -> bool {
        !self.component_app_id.is_empty() && !self.component_access_token.is_empty()
    }
}
