//! Telegram: `socialiteproviders/telegram`, the Telegram Login Widget.
//!
//! The widget isn't an OAuth flow, so Telegram isn't a social login driver: `social::redirect`
//! and `social::user` don't accept `telegram`. Show the widget with [`button`] or [`redirect`],
//! and check the signed callback with [`user`], which returns a [`social::User`] like the other
//! providers' logins.

use std::collections::BTreeMap;
use std::fmt;

use hmac::{Hmac, KeyInit, Mac};
use laravel::auth::social::{self, Provider, Token};
use laravel::config::Section;
use laravel::http::Request;
use laravel::view::Html;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

/// The Telegram settings: the `telegram` entry of `services.php`, with the same environment
/// variables.
#[derive(Clone, Section)]
pub struct TelegramConfig {
    /// The bot's username: `bot`, `TELEGRAM_BOT_NAME`.
    #[env("TELEGRAM_BOT_NAME")]
    pub bot: Option<String>,

    /// The bot's token, which signs the login: `client_secret`, `TELEGRAM_TOKEN`. The `Debug`
    /// output never includes it.
    #[env("TELEGRAM_TOKEN")]
    pub token: Option<String>,

    /// Where the widget sends the user back: `redirect`, `TELEGRAM_REDIRECT_URI`. A path is
    /// relative to the application's URL. When it's `None`, it's `/auth/telegram/callback`.
    #[env("TELEGRAM_REDIRECT_URI")]
    pub redirect: Option<String>,

    /// How many seconds a login stays valid after Telegram signed it (`auth_date`). The PHP
    /// provider has no such setting (see the README).
    #[section(default = 86_400)]
    pub max_age: i64,
}

impl fmt::Debug for TelegramConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TelegramConfig")
            .field("bot", &self.bot)
            .field("token", &self.token.as_ref().map(|_| "[redacted]"))
            .field("redirect", &self.redirect)
            .field("max_age", &self.max_age)
            .finish()
    }
}

fn config() -> TelegramConfig {
    laravel::config().get::<TelegramConfig>().cloned().unwrap_or_default()
}

/// The widget's `<script>` tag: PHP's `getButton()`. It asks for permission for the bot to write
/// to the user, and sends them to `TELEGRAM_REDIRECT_URI`.
///
/// # Panics
///
/// Panics outside an application context.
pub fn button() -> Html {
    let config = config();
    let callback = laravel::url::to(config.redirect.as_deref().unwrap_or("/auth/telegram/callback"));

    Html::raw(format!(
        r#"<script async src="https://telegram.org/js/telegram-widget.js" data-telegram-login="{}" data-size="large" data-userpic="false" data-auth-url="{}" data-request-access="write"></script>"#,
        escape(config.bot.as_deref().unwrap_or_default()),
        escape(&callback),
    ))
}

/// A page with only the widget: PHP's `redirect()`.
///
/// # Panics
///
/// Panics outside an application context.
pub fn redirect() -> Html {
    Html::raw(format!(
        "<!DOCTYPE html>\n<html>\n    <head>\n        <meta charset=\"UTF-8\" />\n\n        <title>Login using Telegram</title>\n    </head>\n    <body>\n        {}\n    </body>\n</html>",
        button()
    ))
}

/// Checks the widget's callback and returns the Telegram user: PHP's `user()`.
///
/// # Errors
///
/// Fails with [`social::Error::InvalidState`] (a `403`) when `id`, `auth_date` or `hash` is
/// missing or malformed, the login is older than [`max_age`](TelegramConfig::max_age) or dated
/// in the future, or the hash isn't the bot's signature; and with
/// [`social::Error::NotConfigured`] when `TELEGRAM_TOKEN` isn't set.
///
/// # Panics
///
/// Panics outside an application context.
pub fn user(request: &Request) -> Result<social::User, social::Error> {
    let query = request.uri().query().unwrap_or_default();
    let fields = url::form_urlencoded::parse(query.as_bytes()).into_owned();
    let config = config();
    let Some(token) = config.token.as_deref().filter(|token| !token.is_empty()) else {
        tracing::warn!("set TELEGRAM_TOKEN to log in with Telegram");
        return Err(social::Error::NotConfigured(Provider::new("telegram")));
    };

    verify(fields, token, config.max_age, laravel::now().timestamp().as_second())
}

/// Checks the widget's fields against the bot's token at a Unix time `now`, and returns the user.
/// [`user`] calls it with the request's query.
///
/// # Errors
///
/// Fails with [`social::Error::InvalidState`] as [`user`] does.
pub fn verify(
    fields: impl IntoIterator<Item = (String, String)>,
    token: &str,
    max_age: i64,
    now: i64,
) -> Result<social::User, social::Error> {
    let fields: BTreeMap<String, String> = fields.into_iter().collect();
    let invalid = || social::Error::InvalidState;

    // 'id' => 'required|numeric'
    let id = fields
        .get("id")
        .filter(|id| id.trim().parse::<f64>().is_ok_and(f64::is_finite));
    let id = id.ok_or_else(invalid)?.clone();
    // 'auth_date' => 'required|date_format:U|before:1 day', and no older than `max_age`
    let auth_date: i64 = fields
        .get("auth_date")
        .filter(|date| !date.is_empty() && date.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|date| date.parse().ok())
        .ok_or_else(invalid)?;
    if auth_date >= now + 86_400 || now - auth_date > max_age {
        return Err(invalid());
    }
    // 'hash' => 'required|size:64'
    let hash = fields
        .get("hash")
        .filter(|hash| hash.chars().count() == 64)
        .ok_or_else(invalid)?;
    let hash = hex::decode(hash).map_err(|_| invalid())?;

    let mut lines: Vec<String> = fields
        .iter()
        .filter(|(key, _)| *key != "hash")
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    lines.sort();
    let mut mac = Hmac::<Sha256>::new_from_slice(&Sha256::digest(token.as_bytes())).expect("HMAC takes any key");
    mac.update(lines.join("\n").as_bytes());
    mac.verify_slice(&hash).map_err(|_| invalid())?;

    let raw: Map<String, Value> = fields
        .into_iter()
        .filter(|(key, _)| key != "auth_date" && key != "hash")
        .map(|(key, value)| (key, Value::String(value)))
        .collect();
    let get = |key: &str| raw.get(key).and_then(Value::as_str).map(str::to_owned);
    let name = format!(
        "{} {}",
        get("first_name").unwrap_or_default(),
        get("last_name").unwrap_or_default()
    )
    .trim()
    .to_owned();

    Ok(social::User {
        provider: Provider::new("telegram"),
        id,
        nickname: get("username").or_else(|| get("first_name")),
        name: (!name.is_empty()).then_some(name),
        email: None,
        avatar: get("photo_url"),
        token: Token {
            access: String::new(),
            refresh: None,
            expires_at: None,
            scopes: Vec::new(),
        },
        raw: Value::Object(raw),
    })
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
