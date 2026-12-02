//! The providers' extra settings: the additional config keys of their `services.php` entries.

use laravel::config::Section;

/// The settings that some providers read besides their client ID, secret and redirect URI, with
/// the same environment variables and defaults as the PHP providers' `services.php` entries.
///
/// The client of every provider comes from `{PROVIDER}_CLIENT_ID`, `{PROVIDER}_CLIENT_SECRET` and
/// `{PROVIDER}_REDIRECT_URI`, which Laravel Rust's social login reads itself.
///
/// A setting without an environment variable in the PHP README has none here either: change it
/// with `with_config`.
#[derive(Debug, Clone, Section)]
pub struct SocialiteProvidersConfig {
    /// Discord: links animated avatars as `.gif`: `discord.allow_gif_avatars`,
    /// `DISCORD_AVATAR_GIF`.
    #[env("DISCORD_AVATAR_GIF", default = true)]
    pub discord_allow_gif_avatars: bool,

    /// Discord: the extension of other avatars, `jpg`, `png` or `webp`:
    /// `discord.avatar_default_extension`, `DISCORD_EXTENSION_DEFAULT`.
    #[env("DISCORD_EXTENSION_DEFAULT", default = "png")]
    pub discord_avatar_default_extension: String,

    /// GitLab: the server's address with a trailing `/`: `gitlab.instance_uri`.
    #[section(default = "https://gitlab.com/")]
    pub gitlab_instance_uri: String,

    /// VKontakte: the language of the profile's names: `vkontakte.lang`.
    #[section(default = "en")]
    pub vkontakte_lang: String,

    /// Azure: the tenant users log in through: `azure.tenant`, `AZURE_TENANT_ID`.
    #[env("AZURE_TENANT_ID", default = "common")]
    pub azure_tenant: String,

    /// Azure: where the profile is read from: `azure.graph_url`, `AZURE_GRAPH_URL`. The access
    /// token is sent there, so only set it to an endpoint you trust.
    #[env("AZURE_GRAPH_URL", default = "https://graph.microsoft.com/v1.0/me")]
    pub azure_graph_url: String,
}
