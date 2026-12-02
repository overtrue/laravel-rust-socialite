use laravel::config::Section;

/// Package-level settings for Overtrue Socialite on Laravel Rust.
#[derive(Debug, Clone, Section)]
pub struct OvertrueSocialiteConfig {
    /// When `false`, the service provider skips auto-registering the WeChat driver.
    #[env("OVERTRUE_SOCIALITE_WECHAT_ENABLED", default = true)]
    pub wechat_enabled: bool,
}
