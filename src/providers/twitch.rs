//! Twitch: `socialiteproviders/twitch`.

use laravel::auth::social::{Driver, Error, Profile, Tokens};
use laravel::config::Config;
use laravel::http::client;
use serde_json::Value;

use super::{client, fetch, string, unverified};

/// Twitch, registered as `twitch`: `TWITCH_CLIENT_ID`, `TWITCH_CLIENT_SECRET`,
/// `TWITCH_REDIRECT_URI`.
///
/// Reads the first user of Helix's `/users`, whose object is `raw`. The email address is
/// unverified: Twitch sends no verification flag.
#[derive(Debug, Clone)]
pub struct Twitch {
    client_id: String,
}

impl Twitch {
    /// The driver, with the client ID that Helix wants in `Client-ID`.
    pub fn new(config: &Config) -> Self {
        Self {
            client_id: client(config, "twitch").0,
        }
    }
}

impl Driver for Twitch {
    fn authorize_url(&self) -> String {
        "https://id.twitch.tv/oauth2/authorize".to_owned()
    }

    fn token_url(&self) -> String {
        "https://id.twitch.tv/oauth2/token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["user:read:email"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, Error> {
        let response = fetch(
            client::get("https://api.twitch.tv/helix/users")
                .accept_json()
                .token(tokens.access_token())
                .header("Client-ID", self.client_id.as_str()),
            "Twitch",
        )
        .await?;
        let user = response.pointer("/data/0").cloned().unwrap_or(Value::Null);

        Ok(Profile {
            id: super::id(&user, "/id"),
            name: string(&user, "/display_name"),
            nickname: string(&user, "/display_name"),
            email: unverified(string(&user, "/email")),
            avatar: string(&user, "/profile_image_url"),
            raw: user,
        })
    }
}
