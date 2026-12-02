use laravel::auth::social::{self, PendingRedirect, Provider};
use laravel::config::Config;
use laravel::container::Registrar;
use overtrue_socialite_wechat::WeChatDriver;

/// Registers the WeChat driver on [`social::Drivers::extend`].
pub fn register_wechat_driver(app: &mut Registrar) {
    extend_wechat(app);
}

/// Calls `app.social().extend("wechat", ...)`.
pub fn extend_wechat(app: &mut Registrar) {
    app.social()
        .extend(Provider::from("wechat"), |config: &Config| {
            WeChatDriver::from_config(config)
        });
}

/// Extra authorize parameters recommended for WeChat on Laravel Rust `0.1.x`.
///
/// Laravel always sends `client_id`; WeChat expects `appid`. Passing the same value under both
/// names keeps redirects compatible with most WeChat deployments.
#[must_use]
pub fn wechat_authorize_parameters(
    client_id: impl Into<String>,
) -> impl IntoIterator<Item = (String, String)> {
    let client_id = client_id.into();
    [
        ("appid".to_owned(), client_id.clone()),
        ("connect_redirect".to_owned(), "1".to_owned()),
    ]
}

/// Starts a WeChat redirect with the recommended extra query parameters.
pub fn wechat_pending_redirect(client_id: impl Into<String>) -> PendingRedirect {
    let params = wechat_authorize_parameters(client_id);
    social::provider("wechat").with(params)
}
