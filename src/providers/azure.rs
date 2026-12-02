//! Microsoft Azure / Entra ID: `socialiteproviders/microsoft-azure`.

use laravel::auth::social::{Driver, Error, Profile, Tokens};
use laravel::config::Config;
use laravel::http::client;

use super::{fetch, string, unverified};
use crate::SocialiteProvidersConfig;

/// Microsoft Azure, registered as `azure`: `AZURE_CLIENT_ID`, `AZURE_CLIENT_SECRET`,
/// `AZURE_REDIRECT_URI`, `AZURE_TENANT_ID` and `AZURE_GRAPH_URL`.
///
/// Unlike Laravel Rust's built-in `microsoft` provider, which reads the ID token, this one asks for
/// `User.Read` and reads the Graph `/me` profile, like the PHP provider. The email address is the
/// `userPrincipalName`, which Microsoft doesn't verify, so it's unverified; `raw["mail"]` holds
/// the mailbox address (PHP's `mail`).
#[derive(Debug, Clone)]
pub struct Azure {
    tenant: String,
    graph_url: String,
}

impl Azure {
    /// The driver, with the tenant and Graph URL from [`SocialiteProvidersConfig`].
    pub fn new(config: &Config) -> Self {
        let settings = config.get::<SocialiteProvidersConfig>().cloned().unwrap_or_default();
        Self {
            tenant: settings.azure_tenant,
            graph_url: settings.azure_graph_url,
        }
    }

    fn base_url(&self) -> String {
        format!("https://login.microsoftonline.com/{}", self.tenant)
    }

    /// Where to send the user to log out of Microsoft: PHP's `getLogoutUrl()`.
    #[must_use]
    pub fn logout_url(&self, redirect_uri: Option<&str>) -> String {
        let url = format!("{}/oauth2/logout", self.base_url());
        match redirect_uri {
            None => url,
            Some(redirect_uri) => {
                let query: String = url::form_urlencoded::Serializer::new(String::new())
                    .append_pair("post_logout_redirect_uri", redirect_uri)
                    .finish();
                format!("{url}?{query}")
            }
        }
    }
}

impl Driver for Azure {
    fn authorize_url(&self) -> String {
        format!("{}/oauth2/v2.0/authorize", self.base_url())
    }

    fn token_url(&self) -> String {
        format!("{}/oauth2/v2.0/token", self.base_url())
    }

    fn scopes(&self) -> &[&str] {
        &["User.Read"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, Error> {
        let user = fetch(
            client::get(self.graph_url.as_str())
                .accept_json()
                .token(tokens.access_token()),
            "Azure",
        )
        .await?;

        Ok(Profile {
            id: super::id(&user, "/id"),
            name: string(&user, "/displayName"),
            nickname: None,
            email: unverified(string(&user, "/userPrincipalName")),
            avatar: None,
            raw: user,
        })
    }
}
