//! The service provider: `SocialiteProvidersServiceProvider`.

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// Registers [`SocialiteProvidersConfig`](crate::SocialiteProvidersConfig) and every provider
/// whose cargo feature is on with Laravel Rust's social login, under the same names as
/// SocialiteProviders (`facebook`, `linkedin`, `discord`, `gitlab`, `slack`, `twitch`, `spotify`,
/// `yandex`, `vkontakte`, `azure`, `twitter`, `x`), and the
/// [`telegram`](crate::providers::telegram) settings:
///
/// ```ignore
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(laravel_socialite_providers::SocialiteProvidersServiceProvider);
///     })
/// ```
///
/// Applications register after packages, so `app.social().extend("discord", ..)` in `src/app.rs`
/// replaces a provider registered here, such as with `Discord::new(config).with_consent()`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SocialiteProvidersServiceProvider;

impl ServiceProvider for SocialiteProvidersServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    #[allow(unused_variables)]
    fn register(&self, app: &mut Registrar) {
        let social = app.social();
        #[cfg(feature = "azure")]
        social.extend("azure", crate::Azure::new);
        #[cfg(feature = "discord")]
        social.extend("discord", crate::Discord::new);
        #[cfg(feature = "facebook")]
        social.extend("facebook", crate::Facebook::new);
        #[cfg(feature = "gitlab")]
        social.extend("gitlab", crate::GitLab::new);
        #[cfg(feature = "linkedin")]
        social.extend("linkedin", |_| crate::LinkedIn);
        #[cfg(feature = "slack")]
        social.extend("slack", |_| crate::Slack);
        #[cfg(feature = "spotify")]
        social.extend("spotify", |_| crate::Spotify);
        #[cfg(feature = "twitch")]
        social.extend("twitch", crate::Twitch::new);
        #[cfg(feature = "vkontakte")]
        social.extend("vkontakte", crate::VKontakte::new);
        #[cfg(feature = "x")]
        social.extend("twitter", |_| crate::X::twitter());
        #[cfg(feature = "x")]
        social.extend("x", |_| crate::X::new());
        #[cfg(feature = "yandex")]
        social.extend("yandex", |_| crate::Yandex);
    }
}
