//! VKontakte: `socialiteproviders/vkontakte`.

use laravel::auth::social::{Driver, Error, Profile, Tokens};
use laravel::config::Config;
use laravel::http::client;

use super::{fetch, string};
use crate::SocialiteProvidersConfig;

/// The VK API version the PHP provider calls.
pub const VERSION: &str = "5.199";

/// VKontakte, registered as `vkontakte`: `VKONTAKTE_CLIENT_ID`, `VKONTAKTE_CLIENT_SECRET`,
/// `VKONTAKTE_REDIRECT_URI`, and the names' language in
/// [`vkontakte_lang`](SocialiteProvidersConfig::vkontakte_lang).
///
/// Reads `users.get` with the PHP provider's fields. VK sends the email address in the token
/// response, which Laravel Rust's social login doesn't hand to drivers, so the profile has no
/// email address (see the README).
#[derive(Debug, Clone)]
pub struct VKontakte {
    lang: String,
    fields: Vec<String>,
}

impl VKontakte {
    /// The driver, with the language from [`SocialiteProvidersConfig`].
    pub fn new(config: &Config) -> Self {
        let settings = config.get::<SocialiteProvidersConfig>().cloned().unwrap_or_default();
        Self {
            lang: settings.vkontakte_lang,
            fields: ["id", "email", "first_name", "last_name", "screen_name", "photo_200"]
                .map(str::to_owned)
                .to_vec(),
        }
    }

    /// Reads these profile fields instead: PHP's `fields()`.
    #[must_use]
    pub fn fields<S: Into<String>>(mut self, fields: impl IntoIterator<Item = S>) -> Self {
        self.fields = fields.into_iter().map(Into::into).collect();
        self
    }
}

impl Driver for VKontakte {
    fn authorize_url(&self) -> String {
        "https://oauth.vk.ru/authorize".to_owned()
    }

    fn token_url(&self) -> String {
        "https://oauth.vk.ru/access_token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["email"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, Error> {
        let response = fetch(
            client::get("https://api.vk.ru/method/users.get").query([
                ("access_token", tokens.access_token()),
                ("fields", &self.fields.join(",")),
                ("lang", &self.lang),
                ("v", VERSION),
            ]),
            "VKontakte",
        )
        .await?;
        let Some(user) = response.pointer("/response/0").cloned() else {
            return Err(Error::Provider(format!("Invalid JSON response from VK: {response}")));
        };

        let first = string(&user, "/first_name").unwrap_or_default();
        let last = string(&user, "/last_name").unwrap_or_default();
        Ok(Profile {
            id: super::id(&user, "/id"),
            name: Some(format!("{first} {last}").trim().to_owned()),
            nickname: string(&user, "/screen_name"),
            email: None,
            avatar: string(&user, "/photo_200"),
            raw: user,
        })
    }
}
