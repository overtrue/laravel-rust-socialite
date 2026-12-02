use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::config::OvertrueSocialiteConfig;
use crate::register::register_wechat_driver;

/// Registers Overtrue Socialite configuration discovery and social login drivers.
pub struct OvertrueSocialiteServiceProvider;

impl ServiceProvider for OvertrueSocialiteServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
        // Discover driver-specific sections in sibling crates (config keys use WECHAT_* env vars).
        config.discover("overtrue_socialite_wechat", env);
    }

    fn register(&self, app: &mut Registrar) {
        if app
            .config()
            .section::<OvertrueSocialiteConfig>()
            .wechat_enabled
        {
            register_wechat_driver(app);
        }
    }

    async fn boot(&self, _app: &Container) -> laravel::Result<()> {
        Ok(())
    }
}
