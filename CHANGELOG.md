# Changelog

All notable changes to this package are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## 0.6.0 — 2026-12-30

- Requires laravel-rust 0.7 (`laravel-rust = "0.7"`), skipping 0.6. The crate uses none of the APIs 0.6 or 0.7 changed, so there are no code changes. Applications on laravel-rust 0.5 keep using 0.5.x. Applications follow the [laravel-rust upgrade guide](https://github.com/laravel/rust-framework/blob/v0.7.0/docs/upgrade.md), through its 0.6 section.
- Dependency updates in the lockfile, including tokio 1.55.1, reqwest 0.13.6 and thiserror 2.0.27.

## 0.5.0 — 2026-12-24

- Requires laravel-rust 0.5 (`laravel-rust = "0.5"`). The crate uses none of the changed APIs, so there are no code changes. Applications on laravel-rust 0.4 keep using 0.4.x. Applications follow the [laravel-rust upgrade guide](https://github.com/laravel/rust-framework/blob/v0.5.0/docs/upgrade.md).
- Dependency updates in the lockfile, including tokio 1.55.0 and libc 0.2.192.

## 0.4.0 — 2026-12-17

- Requires laravel-rust 0.4 (`laravel-rust = "0.4"`; array choices in validation rules, `load_where` on models, a lowercase `Ulid` type). The crate uses none of the changed APIs, so there are no code changes; see laravel-rust's upgrade guide for the application side. Support laravel-rust 0.4, thanks @MElkmeshi, #2.
- Updated the locked dependencies, including tokio 1.54.2 (#1).

## 0.3.0 — 2026-12-09

- Requires laravel-rust 0.3 (`laravel-rust = "0.3"`; unified database API without sqlx, CSRF mismatches answered with 403). The crate uses none of the changed APIs, so nothing else changes for it; see laravel-rust's upgrade guide for the application side.

## 0.2.0 — 2026-12-04

- Requires laravel-rust 0.2. Its `laravel::db::migrations!` macro is now declared at module level (`laravel::db::migrations!(fn migrations = "...");`), so applications on laravel-rust 0.1 stay on the previous release.

## 0.1.1 — 2026-12-02

### Added

- X over OAuth 2.0 (feature `x`, alias `twitter`), ported from Laravel Socialite v5.33.0: the `twitter` provider (Socialite's `twitter-oauth-2`, `TWITTER_*`, `twitter.com` endpoints) and the `x` provider (Socialite's `x`, `X_*`, `x.com` endpoints).
- Telegram Login Widget (feature `telegram`), ported from `socialiteproviders/telegram`: `telegram::button()`, `telegram::redirect()`, and `telegram::user()` / `telegram::verify()`, which check the widget's signature and `auth_date` and return a `social::User`. `TELEGRAM_BOT_NAME`, `TELEGRAM_TOKEN`, `TELEGRAM_REDIRECT_URI`.

## 0.1.0 — 2026-12-02

First release: Facebook, LinkedIn (OpenID), Discord, GitLab, Slack (OpenID), Twitch, Spotify, Yandex, VKontakte and Microsoft Azure, ported from SocialiteProviders at commit `2f88b1c`.
