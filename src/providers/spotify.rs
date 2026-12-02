//! Spotify: `socialiteproviders/spotify`.

use laravel::auth::social::{Driver, Error, Profile, Tokens};
use laravel::http::client;

use super::{fetch, string, unverified};

/// Spotify, registered as `spotify`: `SPOTIFY_CLIENT_ID`, `SPOTIFY_CLIENT_SECRET`,
/// `SPOTIFY_REDIRECT_URI`.
///
/// Like the PHP provider it asks for no scopes by default, so Spotify returns no email address
/// unless you ask for `user-read-email` with `social::provider("spotify").scopes([..])`. The email
/// address is unverified: Spotify sends no verification flag.
#[derive(Debug, Clone, Copy, Default)]
pub struct Spotify;

impl Driver for Spotify {
    fn authorize_url(&self) -> String {
        "https://accounts.spotify.com/authorize".to_owned()
    }

    fn token_url(&self) -> String {
        "https://accounts.spotify.com/api/token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &[]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, Error> {
        let user = fetch(
            client::get("https://api.spotify.com/v1/me")
                .accept_json()
                .token(tokens.access_token()),
            "Spotify",
        )
        .await?;

        Ok(Profile {
            id: super::id(&user, "/id"),
            name: string(&user, "/display_name"),
            nickname: None,
            email: unverified(string(&user, "/email")),
            avatar: string(&user, "/images/0/url"),
            raw: user,
        })
    }
}
