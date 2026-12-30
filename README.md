# overtrue / Laravel Rust Socialite

Community Socialite drivers for [Laravel Rust](https://laravel.com/rust) (`laravel-rust` **0.7.0**). This workspace adds **WeChat** website and open-platform login on top of the official [`laravel::auth::social`](https://laravel.com/rust/docs/social-login) stack (`social::Driver`, `app.social().extend(...)`). It does **not** replace Google, GitHub, or Microsoft, does **not** register autodiscovery, and does **not** ship PHP-style facades—use `Inject<T>` in application code. The WeChat driver follows the behavior of [overtrue/socialite](https://github.com/overtrue/socialite) 4.x [`WeChat.php`](https://github.com/overtrue/socialite/blob/master/src/Providers/WeChat.php).

> **WeChat compatibility in 0.1.0**
> Live WeChat sign-in is blocked on Laravel Rust 0.7.0. Its built-in exchange uses POST with PKCE and drops `openid` from the token response. WeChat expects a GET with `appid` and `secret`, and profile lookup requires `openid`. You can use the URL helpers, user mapping, driver registration and fake login tests today. The example callback below depends on a compatible exchange. A passing fake login does not verify live sign-in.

## Crates

| Crate | Role |
| --- | --- |
| `overtrue-socialite` | Framework-agnostic OAuth URL builders and user mapping |
| `overtrue-laravel-socialite` | `ServiceProvider`, `Section` config, `social().extend` registration |
| `overtrue-socialite-wechat` | `WeChatDriver` implementing `laravel::auth::social::Driver` |

Future drivers (e.g. Douyin, Weibo) should be **sibling crates** under `crates/` and registered from the Laravel crate or the app.

## Install

Rust **≥ 1.99** (matching `laravel-rust` 0.7.0). Pin the framework:

```toml
laravel-rust = { version = "=0.7.0", default-features = false }
```

Install the Laravel integration from crates.io. It includes the WeChat driver.

```toml
overtrue-laravel-socialite = "0.1"
```

For standalone OAuth helpers, use `cargo add overtrue-socialite@0.1`. For direct driver integration, use `cargo add overtrue-socialite-wechat@0.1`.

Register the provider in `src/app.rs` (no autodiscovery):

```rust
use laravel::foundation::{Application, ApplicationBuilder};
use overtrue_laravel_socialite::OvertrueSocialiteServiceProvider;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(OvertrueSocialiteServiceProvider);
        })
        // ...
}
```

The provider calls `app.social().extend("wechat", ...)`. You still add standard social login routes (`/auth/{provider}/redirect` and `/auth/{provider}/callback` in the `web` group) as in the [official guide](https://laravel.com/rust/docs/social-login).

## Feature flags

| Location | Flag / env | Meaning |
| --- | --- | --- |
| `overtrue-laravel-socialite` | `OVERTRUE_SOCIALITE_WECHAT_ENABLED` (default `true`) | When `false`, skips `social().extend("wechat")` |
| App | `laravel-rust` features | Use `default-features = false`; enable `inertia`, `minijinja`, or `database` only if your app needs them |

## Configuration

Laravel Rust reads OAuth client credentials from env:

```ini
WECHAT_CLIENT_ID=your-appid
WECHAT_CLIENT_SECRET=your-secret
# Optional: WECHAT_REDIRECT_URI=/custom/callback
```

WeChat-specific `Section` fields (`overtrue_socialite_wechat::WeChatConfig`):

| Field | Env | Default |
| --- | --- | --- |
| `mode` | `WECHAT_MODE` | `website` (`website` = QR login, `mp` = in-WeChat OAuth) |
| `component_app_id` | `WECHAT_COMPONENT_APP_ID` | `""` |
| `component_access_token` | `WECHAT_COMPONENT_ACCESS_TOKEN` | `""` |
| `lang` | `WECHAT_LANG` | `zh_CN` |
| `with_country_code` | `WECHAT_WITH_COUNTRY_CODE` | `false` |

Override in tests or locally with `Application::configure().with_config(...)`.

## Register the driver (manual)

If you prefer not to use the service provider:

```rust
use laravel::Application;
use overtrue_laravel_socialite::register_wechat_driver;

Application::configure().with_services(|app| {
    register_wechat_driver(app);
});
```

## Redirect and callback

WeChat expects `appid` and `#wechat_redirect` on authorize URLs. Laravel Rust always adds `client_id`, PKCE, and standard OAuth query params. Use the helper so `appid` matches `WECHAT_CLIENT_ID`:

```rust
use laravel::auth::social;
use laravel::config::Config;
use laravel::container::Inject;
use laravel::http::Redirect;
use overtrue_laravel_socialite::wechat_pending_redirect;

async fn redirect(config: Inject<Config>) -> laravel::Result<Redirect> {
  let client_id = config.social.client("wechat").unwrap().client_id.clone();
  wechat_pending_redirect(client_id).redirect()
}

async fn callback() -> laravel::Result<Redirect> {
    let user = social::user("wechat").await?;
    // find or create user by user.provider + user.id
    Ok(Redirect::to("/dashboard"))
}
```

## Test

```rust
use laravel::auth::social::{self, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn wechat_fake_login(app: Application) {
    app.scope(async || {
        let _fake = social::fake().with(
            "wechat",
            User::fake("o-123").name("Taylor"),
        );
        app.get("/auth/wechat/callback").await.assert_ok();
    })
    .await;
}
```

Package integration tests live under `crates/overtrue-laravel-socialite/tests/` using `Application::configure().for_testing(...).with_providers(...)`.

## Constraints & stability

- **Version lock:** `laravel-rust = "=0.7.0"`. Social login APIs may change across pre-1.0 releases; expect breaking upgrades.
- **WeChat vs RFC 6749:** Official social login always (a) sends `client_id` and PKCE on authorize, (b) **POST**s `grant_type`, `code_verifier`, etc. to `token_url`, and (c) deserializes only standard token fields—**not** WeChat's `openid`. Real WeChat token exchange uses **GET** with `appid`/`secret`. Until `laravel-rust` adds provider-specific token/exchange hooks, treat production WeChat OAuth as **blocked upstream**; this repo ships a correct `Driver::user` profile fetch and documents workarounds (`OpenIdBridge`, test `id_token`).
- **openid bridge:** `WeChatDriver::openid_bridge()` + `record_wechat_token_response` for code that can observe raw token JSON. Prefer an upstream fix that passes token extras into `Tokens`.

## Troubleshooting

| Symptom | Likely cause | Fix |
| --- | --- | --- |
| `Unknown provider` for `wechat` | Provider not registered | `with_providers(OvertrueSocialiteServiceProvider)` or `register_wechat_driver` |
| `Not Found` on redirect | Missing `WECHAT_CLIENT_ID` / `WECHAT_CLIENT_SECRET` | Set env vars; check logs for variable names |
| `social login needs a session` | Routes outside `web` | Register redirect/callback in `routing.web(...)` |
| `WeChat login needs openid` | Token response not bridged | Use `OpenIdBridge` or test with `social::fake()` |
| WeChat rejects authorize URL | Missing `appid` | `wechat_pending_redirect` or `.with([("appid", ...)])` |
| `compile error` on `laravel` | Wrong crate | Use **`laravel-rust`** 0.7.0 (lib name `laravel`), not crates.io `laravel` CLI helper |

## License

MIT — see [LICENSE](https://github.com/overtrue/laravel-rust-socialite/blob/main/LICENSE).