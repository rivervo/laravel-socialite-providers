//! Facebook: `socialiteproviders/facebook`, which is Laravel Socialite's `FacebookProvider`.

use hmac::{Hmac, KeyInit, Mac};
use laravel::auth::social::{Driver, Error, Profile, Tokens};
use laravel::config::Config;
use laravel::http::client;
use sha2::Sha256;

use super::{client, fetch, string, unverified};

const GRAPH_URL: &str = "https://graph.facebook.com";
const VERSION: &str = "v23.0";
const FIELDS: [&str; 6] = ["name", "email", "gender", "verified", "link", "picture.width(1920)"];

/// Facebook, registered as `facebook`: `FACEBOOK_CLIENT_ID`, `FACEBOOK_CLIENT_SECRET`,
/// `FACEBOOK_REDIRECT_URI`.
///
/// Reads `/me` from the Graph API with the `fields` of the PHP provider and an `appsecret_proof`.
/// Facebook doesn't say whether it verified the email address, so it's unverified.
#[derive(Debug, Clone)]
pub struct Facebook {
    client_secret: String,
}

impl Facebook {
    /// The driver, with the client secret that signs the `appsecret_proof`.
    pub fn new(config: &Config) -> Self {
        Self {
            client_secret: client(config, "facebook").1,
        }
    }

    /// `hash_hmac('sha256', $token, $clientSecret)`.
    fn proof(&self, token: &str) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(self.client_secret.as_bytes()).expect("HMAC takes any key");
        mac.update(token.as_bytes());
        hex::encode(mac.finalize().into_bytes())
    }
}

impl Driver for Facebook {
    fn authorize_url(&self) -> String {
        format!("https://www.facebook.com/{VERSION}/dialog/oauth")
    }

    fn token_url(&self) -> String {
        format!("{GRAPH_URL}/{VERSION}/oauth/access_token")
    }

    fn scopes(&self) -> &[&str] {
        &["email"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, Error> {
        let token = tokens.access_token();
        let mut query = vec![("access_token", token.to_owned()), ("fields", FIELDS.join(","))];
        if !self.client_secret.is_empty() {
            query.push(("appsecret_proof", self.proof(token)));
        }
        let user = fetch(
            client::get(format!("{GRAPH_URL}/{VERSION}/me"))
                .accept_json()
                .query(query),
            "Facebook",
        )
        .await?;

        Ok(Profile {
            id: super::id(&user, "/id"),
            name: string(&user, "/name"),
            nickname: None,
            email: unverified(string(&user, "/email")),
            avatar: string(&user, "/picture/data/url"),
            raw: user,
        })
    }
}
