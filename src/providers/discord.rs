//! Discord: `socialiteproviders/discord`.

use laravel::auth::social::{Driver, Email, Error, Profile, Tokens};
use laravel::config::Config;
use laravel::http::client;
use serde_json::Value;

use super::{fetch, string};
use crate::SocialiteProvidersConfig;

/// Discord, registered as `discord`: `DISCORD_CLIENT_ID`, `DISCORD_CLIENT_SECRET`,
/// `DISCORD_REDIRECT_URI`, plus `DISCORD_AVATAR_GIF` and `DISCORD_EXTENSION_DEFAULT`.
///
/// Like the PHP provider, it asks with `prompt=none`, so a user who approved the application
/// before isn't asked again; [`with_consent`](Self::with_consent) leaves it out. The email address
/// is verified when Discord's `verified` is `true`.
#[derive(Debug, Clone)]
pub struct Discord {
    consent: bool,
    allow_gif_avatars: bool,
    avatar_default_extension: String,
}

impl Discord {
    /// The driver, with the avatar settings from [`SocialiteProvidersConfig`].
    pub fn new(config: &Config) -> Self {
        let settings = config.get::<SocialiteProvidersConfig>().cloned().unwrap_or_default();
        Self {
            consent: false,
            allow_gif_avatars: settings.discord_allow_gif_avatars,
            avatar_default_extension: settings.discord_avatar_default_extension,
        }
    }

    /// Always shows Discord's consent screen: PHP's `withConsent()`, for every login with this
    /// driver.
    #[must_use]
    pub fn with_consent(mut self) -> Self {
        self.consent = true;
        self
    }

    fn avatar(&self, user: &Value) -> Option<String> {
        let avatar = user
            .get("avatar")
            .and_then(Value::as_str)
            .filter(|avatar| !avatar.is_empty())?;
        let is_gif = avatar.find("a_").is_some_and(|at| avatar.len() > at + 2);
        let extension = if self.allow_gif_avatars && is_gif {
            "gif"
        } else {
            &self.avatar_default_extension
        };

        Some(format!(
            "https://cdn.discordapp.com/avatars/{}/{avatar}.{extension}",
            super::id(user, "/id")
        ))
    }
}

impl Driver for Discord {
    fn authorize_url(&self) -> String {
        let url = "https://discord.com/api/oauth2/authorize";
        if self.consent {
            url.to_owned()
        } else {
            format!("{url}?prompt=none")
        }
    }

    fn token_url(&self) -> String {
        "https://discord.com/api/oauth2/token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["identify", "email"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, Error> {
        let user = fetch(
            client::get("https://discord.com/api/users/@me").token(tokens.access_token()),
            "Discord",
        )
        .await?;

        let username = string(&user, "/username");
        let nickname = username
            .as_ref()
            .map(|username| match user.get("discriminator").and_then(Value::as_str) {
                Some(discriminator) if discriminator != "0" => format!("{username}#{discriminator}"),
                _ => username.clone(),
            });

        Ok(Profile {
            id: super::id(&user, "/id"),
            name: username,
            nickname,
            email: string(&user, "/email").map(|address| Email {
                address,
                verified: user.get("verified").and_then(Value::as_bool) == Some(true),
            }),
            avatar: self.avatar(&user),
            raw: user,
        })
    }
}
