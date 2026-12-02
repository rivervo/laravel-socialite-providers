//! Yandex: `socialiteproviders/yandex`.

use laravel::auth::social::{Driver, Error, Profile, Tokens};
use laravel::http::client;

use super::{fetch, string, unverified};

/// Yandex ID, registered as `yandex`: `YANDEX_CLIENT_ID`, `YANDEX_CLIENT_SECRET`,
/// `YANDEX_REDIRECT_URI`.
///
/// Reads `login.yandex.ru/info`. The scopes are the ones set on the application at Yandex, as in
/// PHP. The email address (`default_email`) is unverified: Yandex sends no verification flag.
#[derive(Debug, Clone, Copy, Default)]
pub struct Yandex;

impl Driver for Yandex {
    fn authorize_url(&self) -> String {
        "https://oauth.yandex.ru/authorize".to_owned()
    }

    fn token_url(&self) -> String {
        "https://oauth.yandex.ru/token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &[]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, Error> {
        let user = fetch(
            client::get("https://login.yandex.ru/info")
                .token(tokens.access_token())
                .query([("format", "json")]),
            "Yandex",
        )
        .await?;

        let avatar_id = string(&user, "/default_avatar_id").unwrap_or_default();
        Ok(Profile {
            id: super::id(&user, "/id"),
            name: string(&user, "/real_name"),
            nickname: string(&user, "/login"),
            email: unverified(string(&user, "/default_email")),
            avatar: Some(format!("https://avatars.yandex.net/get-yapic/{avatar_id}/islands-200")),
            raw: user,
        })
    }
}
