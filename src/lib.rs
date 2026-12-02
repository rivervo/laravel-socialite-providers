//! More social login providers for Laravel Rust: a port of
//! [SocialiteProviders](https://github.com/SocialiteProviders/Providers). Each provider is a
//! [`Driver`](laravel::auth::social::Driver) for the framework's own social login, so
//! `social::redirect("discord")` and `social::user("discord")` work like the built-in `google`.
//! See the [README](https://github.com/rivervo/laravel-socialite-providers) for the guide.

mod config;
mod provider;
pub mod providers;

pub use crate::config::SocialiteProvidersConfig;
pub use crate::provider::SocialiteProvidersServiceProvider;
#[cfg(feature = "azure")]
pub use crate::providers::azure::Azure;
#[cfg(feature = "discord")]
pub use crate::providers::discord::Discord;
#[cfg(feature = "facebook")]
pub use crate::providers::facebook::Facebook;
#[cfg(feature = "gitlab")]
pub use crate::providers::gitlab::GitLab;
#[cfg(feature = "linkedin")]
pub use crate::providers::linkedin::LinkedIn;
#[cfg(feature = "slack")]
pub use crate::providers::slack::Slack;
#[cfg(feature = "spotify")]
pub use crate::providers::spotify::Spotify;
#[cfg(feature = "telegram")]
pub use crate::providers::telegram;
#[cfg(feature = "twitch")]
pub use crate::providers::twitch::Twitch;
#[cfg(feature = "vkontakte")]
pub use crate::providers::vkontakte::VKontakte;
#[cfg(feature = "x")]
pub use crate::providers::x::X;
#[cfg(feature = "yandex")]
pub use crate::providers::yandex::Yandex;
