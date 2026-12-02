//! The providers, one module per cargo feature.

#[cfg(feature = "azure")]
pub mod azure;
#[cfg(feature = "discord")]
pub mod discord;
#[cfg(feature = "facebook")]
pub mod facebook;
#[cfg(feature = "gitlab")]
pub mod gitlab;
#[cfg(feature = "linkedin")]
pub mod linkedin;
#[cfg(feature = "slack")]
pub mod slack;
#[cfg(feature = "spotify")]
pub mod spotify;
#[cfg(feature = "telegram")]
pub mod telegram;
#[cfg(feature = "twitch")]
pub mod twitch;
#[cfg(feature = "vkontakte")]
pub mod vkontakte;
#[cfg(feature = "x")]
pub mod x;
#[cfg(feature = "yandex")]
pub mod yandex;

#[allow(unused_imports)]
pub(crate) use support::*;

#[allow(dead_code)]
mod support {
    use laravel::auth::social::{Email, Error};
    use laravel::config::Config;
    use laravel::http::client::PendingRequest;
    use serde_json::Value;

    /// Sends a profile request and reads its JSON body, failing the login on any error.
    pub(crate) async fn fetch(request: PendingRequest, label: &str) -> Result<Value, Error> {
        request
            .ensure_successful()
            .send()
            .await
            .and_then(|response| response.json())
            .map_err(|error| Error::Provider(format!("couldn't fetch {label}'s profile: {error}")))
    }

    /// The string at a JSON pointer, such as `/picture/data/url`.
    pub(crate) fn string(value: &Value, pointer: &str) -> Option<String> {
        value.pointer(pointer)?.as_str().map(str::to_owned)
    }

    /// An ID that the provider sends as a string or a number.
    pub(crate) fn id(value: &Value, pointer: &str) -> String {
        match value.pointer(pointer) {
            Some(Value::String(id)) => id.clone(),
            Some(Value::Number(id)) => id.to_string(),
            _ => String::new(),
        }
    }

    /// An email address the provider doesn't say it verified.
    pub(crate) fn unverified(address: Option<String>) -> Option<Email> {
        address.map(|address| Email {
            address,
            verified: false,
        })
    }

    /// The configured client ID and secret of a provider, empty when they aren't set (social login
    /// then refuses the provider before its driver runs).
    pub(crate) fn client(config: &Config, provider: &str) -> (String, String) {
        config
            .social
            .client(provider)
            .map(|client| (client.client_id.clone(), client.client_secret.clone()))
            .unwrap_or_default()
    }
}
