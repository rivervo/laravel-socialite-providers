//! X (Twitter) over OAuth 2.0: Laravel Socialite's `twitter-oauth-2` (`TwitterProvider`) and `x`
//! (`XProvider`) drivers.

use laravel::auth::social::{Driver, Email, Error, Profile, Tokens};
use laravel::http::client;
use serde_json::Value;

use super::{fetch, string};

/// X over OAuth 2.0. Two drivers share it, as in Laravel Socialite:
///
/// - `twitter` (Socialite's `twitter-oauth-2`, `TwitterProvider`): `TWITTER_CLIENT_ID`,
///   `TWITTER_CLIENT_SECRET`, `TWITTER_REDIRECT_URI`, with the `twitter.com` endpoints.
/// - `x` (Socialite's `x`, `XProvider`): `X_CLIENT_ID`, `X_CLIENT_SECRET`, `X_REDIRECT_URI`, with
///   the `x.com` endpoints.
///
/// Both ask for `users.read users.email tweet.read` and read `/2/users/me` with
/// `profile_image_url,confirmed_email`. The email address is X's `confirmed_email`, so it's
/// verified.
#[derive(Debug, Clone, Copy)]
pub struct X {
    twitter: bool,
}

impl X {
    /// Socialite's `twitter-oauth-2` driver, on the `twitter.com` endpoints.
    #[must_use]
    pub const fn twitter() -> Self {
        Self { twitter: true }
    }

    /// Socialite's `x` driver, on the `x.com` endpoints.
    #[must_use]
    pub const fn new() -> Self {
        Self { twitter: false }
    }

    const fn api(self) -> &'static str {
        if self.twitter {
            "https://api.twitter.com"
        } else {
            "https://api.x.com"
        }
    }
}

impl Default for X {
    fn default() -> Self {
        Self::new()
    }
}

impl Driver for X {
    fn authorize_url(&self) -> String {
        if self.twitter {
            "https://twitter.com/i/oauth2/authorize".to_owned()
        } else {
            "https://x.com/i/oauth2/authorize".to_owned()
        }
    }

    fn token_url(&self) -> String {
        format!("{}/2/oauth2/token", self.api())
    }

    fn scopes(&self) -> &[&str] {
        &["users.read", "users.email", "tweet.read"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, Error> {
        let response = fetch(
            client::get(format!("{}/2/users/me", self.api()))
                .token(tokens.access_token())
                .query([("user.fields", "profile_image_url,confirmed_email")]),
            "X",
        )
        .await?;
        let user = response.get("data").cloned().unwrap_or(Value::Null);

        Ok(Profile {
            id: super::id(&user, "/id"),
            name: string(&user, "/name"),
            nickname: string(&user, "/username"),
            email: string(&user, "/confirmed_email").map(|address| Email {
                address,
                verified: true,
            }),
            avatar: string(&user, "/profile_image_url"),
            raw: user,
        })
    }
}
