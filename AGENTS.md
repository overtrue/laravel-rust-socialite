# Agent guide — overtrue/laravel-rust-socialite

## Goal

Add **Socialite-style OAuth drivers** for Laravel Rust without a parallel auth stack. Always hook **`laravel::auth::social::Driver`** and **`Registrar::social().extend`**.

## Workspace layout

```
crates/overtrue-socialite/           # no laravel dependency
crates/overtrue-laravel-socialite/   # ServiceProvider + register helpers
crates/overtrue-socialite-wechat/    # one driver crate per provider
```

When adding a driver: create `crates/overtrue-socialite-<name>/`, implement `Driver`, register from `OvertrueSocialiteServiceProvider` or document manual `extend`.

## Hard rules

1. Crate prefix **`overtrue-`**, never `laravel-rust-*` or bare `laravel-*`.
2. Depend on **`laravel-rust = "=0.1.4"`**, `default-features = false`, extra features only if required.
3. No autodiscovery: apps use `with_providers(OvertrueSocialiteServiceProvider)`.
4. No facades; document `Inject<T>`.
5. Do not reimplement Google / GitHub / Microsoft.
6. Tests: `#[laravel::test]`, `Application::configure().for_testing(env!("CARGO_MANIFEST_DIR"))`, `with_providers(...)`.
7. Before push: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
8. Rust toolchain **≥ 1.99** (`rust-toolchain.toml`).

## WeChat-specific

- Modeled on overtrue/socialite `WeChat.php` (scopes, URLs, userinfo mapping).
- **Framework gaps (0.1.4):** POST+PKCE token exchange vs WeChat GET; `openid` dropped from token JSON. Document in README; use `OpenIdBridge` / `social::fake()` in tests—not a second login pipeline.

## PR expectations

- English README section updates for install/config/troubleshooting.
- Integration test proving `social().extend("wechat")` and `social::fake()`.