use laravel::auth::social::{self, Provider};
use laravel::foundation::{Application, ApplicationBuilder};
use laravel::http::Redirect;
use laravel::prelude::*;
use laravel::routing::Params;
use overtrue_laravel_socialite::OvertrueSocialiteServiceProvider;
use serde_json::json;

async fn social_redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    social::redirect(provider)
}

async fn social_callback(Params(provider): Params<Provider>) -> laravel::Result<Response> {
    let _user = social::user(provider).await?;
    Ok(Json(json!({ "ok": true })).into_response())
}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("WECHAT_CLIENT_ID", "wx-test-appid"),
            ("WECHAT_CLIENT_SECRET", "wx-test-secret"),
            ("WECHAT_MODE", "website"),
            ("GOOGLE_CLIENT_ID", "google-id"),
            ("GOOGLE_CLIENT_SECRET", "google-secret"),
        ])
        .with_providers(|providers| {
            providers.add(OvertrueSocialiteServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/auth/{provider}/redirect", social_redirect);
                route.get("/auth/{provider}/callback", social_callback);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
