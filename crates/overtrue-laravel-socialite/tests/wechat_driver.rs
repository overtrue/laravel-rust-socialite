use laravel::auth::social::{self, User};
use laravel::testing::prelude::*;
use serde_json::json;

mod common;
use common::create;

#[laravel::test(app = create)]
async fn wechat_driver_registers_and_fake_login_works(app: Application) {
    app.scope(async || {
        let fake = social::fake().with(
            "wechat",
            User::fake("o-wechat-123")
                .name("Taylor")
                .raw(json!({ "nickname": "Taylor" })),
        );

        let response = app.get("/auth/wechat/redirect").await;

        response.assert_redirect();
        fake.assert_redirected("wechat");

        app.get("/auth/wechat/callback")
            .await
            .assert_ok()
            .assert_exact_json(json!({ "ok": true }));

        drop(fake);
    })
    .await;
}

#[laravel::test(app = create)]
async fn wechat_is_unknown_before_provider_registration() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .create();

    app.scope(async || {
        app.get("/auth/wechat/redirect").await.assert_not_found();
    })
    .await;
}

#[laravel::test(app = create)]
async fn built_in_providers_remain_when_wechat_extends(app: Application) {
    app.scope(async || {
        let google = app.get("/auth/google/redirect").await;
        google.assert_redirect();
        assert!(
            google
                .header("location")
                .unwrap()
                .contains("accounts.google.com")
        );
    })
    .await;
}
