//! LinkedIn: `socialiteproviders/linkedin`, which is Laravel Socialite's `LinkedInOpenIdProvider`.

use laravel::auth::social::{Driver, Email, Error, Profile, Tokens};
use laravel::http::client;
use serde_json::Value;

use super::{fetch, string};

/// LinkedIn with OpenID Connect, registered as `linkedin`: `LINKEDIN_CLIENT_ID`,
/// `LINKEDIN_CLIENT_SECRET`, `LINKEDIN_REDIRECT_URI`.
///
/// The email address is verified when LinkedIn's `email_verified` is `true`.
#[derive(Debug, Clone, Copy, Default)]
pub struct LinkedIn;

impl Driver for LinkedIn {
    fn authorize_url(&self) -> String {
        "https://www.linkedin.com/oauth/v2/authorization".to_owned()
    }

    fn token_url(&self) -> String {
        "https://www.linkedin.com/oauth/v2/accessToken".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["openid", "profile", "email"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, Error> {
        let user = fetch(
            client::get("https://api.linkedin.com/v2/userinfo")
                .token(tokens.access_token())
                .header("X-RestLi-Protocol-Version", "2.0.0")
                .query([(
                    "projection",
                    "(sub,email,email_verified,name,given_name,family_name,picture)",
                )]),
            "LinkedIn",
        )
        .await?;

        Ok(Profile {
            id: super::id(&user, "/sub"),
            name: string(&user, "/name"),
            nickname: None,
            email: string(&user, "/email").map(|address| Email {
                address,
                verified: user.get("email_verified").and_then(Value::as_bool) == Some(true),
            }),
            avatar: string(&user, "/picture"),
            raw: user,
        })
    }
}
