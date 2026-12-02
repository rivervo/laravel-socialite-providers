//! GitLab: `socialiteproviders/gitlab`.

use laravel::auth::social::{Driver, Error, Profile, Tokens};
use laravel::config::Config;
use laravel::http::client;

use super::{fetch, string, unverified};
use crate::SocialiteProvidersConfig;

/// GitLab, registered as `gitlab`: `GITLAB_CLIENT_ID`, `GITLAB_CLIENT_SECRET`,
/// `GITLAB_REDIRECT_URI`, and the server in
/// [`gitlab_instance_uri`](SocialiteProvidersConfig::gitlab_instance_uri).
///
/// Reads `api/v4/user`. GitLab doesn't say whether it verified the email address, so it's
/// unverified.
#[derive(Debug, Clone)]
pub struct GitLab {
    instance_uri: String,
}

impl GitLab {
    /// The driver, for the server in [`SocialiteProvidersConfig`].
    pub fn new(config: &Config) -> Self {
        let settings = config.get::<SocialiteProvidersConfig>().cloned().unwrap_or_default();
        Self::for_instance(settings.gitlab_instance_uri)
    }

    /// The driver for a GitLab server, such as `https://gitlab.example.com/`.
    pub fn for_instance(instance_uri: impl Into<String>) -> Self {
        Self {
            instance_uri: instance_uri.into(),
        }
    }
}

impl Driver for GitLab {
    fn authorize_url(&self) -> String {
        format!("{}oauth/authorize", self.instance_uri)
    }

    fn token_url(&self) -> String {
        format!("{}oauth/token", self.instance_uri)
    }

    fn scopes(&self) -> &[&str] {
        &["read_user"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, Error> {
        let user = fetch(
            client::get(format!("{}api/v4/user", self.instance_uri)).token(tokens.access_token()),
            "GitLab",
        )
        .await?;

        Ok(Profile {
            id: super::id(&user, "/id"),
            name: string(&user, "/name"),
            nickname: string(&user, "/username"),
            email: unverified(string(&user, "/email")),
            avatar: string(&user, "/avatar_url"),
            raw: user,
        })
    }
}
