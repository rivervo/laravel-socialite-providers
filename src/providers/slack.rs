//! Slack: `socialiteproviders/slack`, in its OpenID Connect mode.

use laravel::auth::social::{Driver, Email, Error, Profile, Tokens};
use laravel::http::client;
use serde_json::Value;

use super::{fetch, string};

/// Slack with OpenID Connect ("Sign in with Slack"), registered as `slack`: `SLACK_CLIENT_ID`,
/// `SLACK_CLIENT_SECRET`, `SLACK_REDIRECT_URI`.
///
/// This is the PHP provider's mode after `setUserScopes(['openid', 'email', 'profile'])`. The
/// email address is verified when Slack's `email_verified` is `true`, and the team's ID is in
/// `raw["https://slack.com/team_id"]` (PHP's `organization_id`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Slack;

impl Driver for Slack {
    fn authorize_url(&self) -> String {
        "https://slack.com/openid/connect/authorize".to_owned()
    }

    fn token_url(&self) -> String {
        "https://slack.com/api/openid.connect.token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["openid", "email", "profile"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, Error> {
        let user = fetch(
            client::get("https://slack.com/api/openid.connect.userInfo").token(tokens.access_token()),
            "Slack",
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
