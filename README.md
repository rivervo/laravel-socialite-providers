# Socialite Providers for Laravel Rust

More providers for [Laravel Rust](https://github.com/laravel/rust-framework)'s social login: a port of [SocialiteProviders](https://github.com/SocialiteProviders/Providers) (`socialiteproviders/*`).

Laravel Rust signs users in with Google, GitHub and Microsoft out of the box. This crate adds the most used SocialiteProviders as drivers for that same social login, so `social::redirect("discord")`, `social::user("discord")` and `social::fake()` work exactly like they do for `google`. There is no separate OAuth flow: the framework keeps handling state, PKCE, the session and the token exchange.

Ported from the SocialiteProviders monorepo at commit [`2f88b1c`](https://github.com/SocialiteProviders/Providers/tree/2f88b1ccfb044b7c9507dde3346247c584cd0481) (19.11.2026; the repository publishes no releases). Facebook and LinkedIn in SocialiteProviders are Laravel Socialite's own providers, ported from `laravel/socialite` v5.33.0.

This is a community port maintained by [Rivervo](https://rivervo.com). It is not an official package of SocialiteProviders or Laravel.

| Provider | Name | Cargo feature | PHP package |
| --- | --- | --- | --- |
| Facebook | `facebook` | `facebook` | `socialiteproviders/facebook` |
| LinkedIn (OpenID Connect) | `linkedin` | `linkedin` | `socialiteproviders/linkedin` |
| Discord | `discord` | `discord` | `socialiteproviders/discord` |
| GitLab | `gitlab` | `gitlab` | `socialiteproviders/gitlab` |
| Slack (OpenID Connect) | `slack` | `slack` | `socialiteproviders/slack` |
| Twitch | `twitch` | `twitch` | `socialiteproviders/twitch` |
| Spotify | `spotify` | `spotify` | `socialiteproviders/spotify` |
| Yandex | `yandex` | `yandex` | `socialiteproviders/yandex` |
| VKontakte | `vkontakte` | `vkontakte` | `socialiteproviders/vkontakte` |
| Microsoft Azure / Entra ID | `azure` | `azure` | `socialiteproviders/microsoft-azure` |

## Installation

```sh
cargo add laravel-socialite-providers
```

Every provider is on by default. To compile only some, turn the defaults off:

```sh
cargo add laravel-socialite-providers --no-default-features --features discord,gitlab
```

Register the service provider in `src/app.rs`. It registers each enabled provider under its SocialiteProviders name:

```rust
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(laravel_socialite_providers::SocialiteProvidersServiceProvider);
        })
        // ...
}
```

There are no migrations: prepare your `users` table as the [social login guide](https://github.com/laravel/rust-framework/blob/0.x/docs/social-login.md#preparing-your-users-table) describes.

## Configuration

Each provider reads the same environment variables as its `services.php` entry in SocialiteProviders. Set only the providers your application offers; a provider without its client ID and secret answers `404`:

```ini
FACEBOOK_CLIENT_ID=
FACEBOOK_CLIENT_SECRET=
FACEBOOK_REDIRECT_URI=

DISCORD_CLIENT_ID=
DISCORD_CLIENT_SECRET=
DISCORD_REDIRECT_URI=
# optional
DISCORD_AVATAR_GIF=true
DISCORD_EXTENSION_DEFAULT=png

AZURE_CLIENT_ID=
AZURE_CLIENT_SECRET=
AZURE_REDIRECT_URI=
AZURE_TENANT_ID=common
# optional; the access token is sent here, so only set a trusted endpoint
AZURE_GRAPH_URL=https://graph.microsoft.com/v1.0/me
```

The same three `{PROVIDER}_CLIENT_ID`, `{PROVIDER}_CLIENT_SECRET` and `{PROVIDER}_REDIRECT_URI` variables work for `LINKEDIN`, `GITLAB`, `SLACK`, `TWITCH`, `SPOTIFY`, `YANDEX` and `VKONTAKTE`. Without `*_REDIRECT_URI`, the callback is `/auth/{provider}/callback`, as for the built-in providers.

Settings that have no environment variable in the PHP README (GitLab's `instance_uri`, VKontakte's `lang`) live in `SocialiteProvidersConfig` and are changed with `with_config`:

```rust
use laravel_socialite_providers::SocialiteProvidersConfig;

Application::configure()
    .with_config(|config, _| {
        let providers = config.section_mut::<SocialiteProvidersConfig>();
        providers.gitlab_instance_uri = "https://gitlab.example.com/".to_owned();
        providers.vkontakte_lang = "ru".to_owned();
    })
```

## Usage

Use the routes and callback handler from the [social login guide](https://github.com/laravel/rust-framework/blob/0.x/docs/social-login.md#routing) unchanged: the `{provider}` parameter now also accepts `discord`, `facebook` and the others.

```tsx
<Link href="/auth/discord/redirect">Continue with Discord</Link>
```

Extra scopes and parameters work through `social::provider`, as for the built-in providers:

```rust
social::provider("spotify").scopes(["user-read-email"]).redirect()
```

### Profile fields

`social::User` gets `id`, `nickname`, `name`, `email` and `avatar` from the same fields as the PHP provider's `mapUserToObject`, and `raw` holds the provider's response, so PHP's extra fields are there too (Facebook's `link`, LinkedIn's `given_name`/`family_name`, Azure's `mail`, Slack's `https://slack.com/team_id`).

Only link accounts by `verified_email()`. It returns an address only where the provider explicitly reports that it verified it:

| Provider | Email verified when |
| --- | --- |
| LinkedIn, Slack | `email_verified` is `true` |
| Discord | `verified` is `true` |
| Facebook, GitLab, Twitch, Spotify, Yandex, Azure | never: these send no verification flag, so `verified_email()` is `None` and `email` still holds the address |
| VKontakte | no address (see below) |

### Provider notes

- **Discord** asks with `prompt=none`, like the PHP provider. PHP's `withConsent()` is a driver option here: register your own `discord` with `app.social().extend("discord", |config| Discord::new(config).with_consent())`.
- **GitLab** works with gitlab.com or a self-hosted server (`gitlab_instance_uri`, or `GitLab::for_instance(..)`).
- **Slack** uses Sign in with Slack (OpenID Connect): the PHP provider's mode with `setUserScopes(['openid', 'email', 'profile'])`.
- **Azure** differs from the built-in `microsoft` provider: it asks for `User.Read`, reads the Graph `/me` profile and uses `AZURE_*` variables, like `socialiteproviders/microsoft-azure`. `Azure::logout_url(..)` is PHP's `getLogoutUrl()`.
- **VKontakte** calls `users.get` (API 5.199) with PHP's fields and `lang`; `VKontakte::fields(..)` is PHP's `fields()`.

## Testing

Fake the providers with `social::fake()`, exactly as the [guide](https://github.com/laravel/rust-framework/blob/0.x/docs/social-login.md#testing) shows:

```rust
let social = social::fake().with("discord", social::User::fake("80351110224678912").name("nelly"));
```

The crate's own tests run every provider through the real redirect, callback and token exchange against the HTTP client's fake:

```sh
cargo test
```

## Differences from PHP

- **Built on Laravel Rust's social login**, not on Socialite's `AbstractProvider`: the framework sends the client ID and secret in the token request's form, adds PKCE, and keeps the state in the session. Stateless logins, `userFromToken`, `refreshToken` and `getAccessTokenResponse` belong to the framework and are not part of this crate.
- **Verified email**: PHP has no such concept; here an address is verified only where the provider reports it (table above).
- **VKontakte has no email**: VK sends the address in the token response, which the framework does not pass to drivers. Planned for 0.2 together with a framework change.
- **Slack** is ported in its OpenID Connect mode only. The PHP provider's default mode (`identity.*` user scopes, `oauth.v2.access`, bot scopes) puts the user token under `authed_user` and the scopes in `user_scope`, which the framework's token exchange cannot read.
- **Discord's `withConsent()`** is per driver, not per request.
- **Facebook** reads the Graph `/me` profile only; Limited Login ID tokens (`userFromToken` with a nonce) are not ported. `fields()`, `asPopup()`, `reRequest()` and `usingGraphVersion()` are not ported; pass `display`/`auth_type` with `social::provider("facebook").with([..])`.
- **Azure's `PROXY`** setting is not ported.

## Not yet ported (planned for 0.2)

- **Sign in with Apple** (`apple`): Apple returns the callback as a cross-site `POST` (`response_mode=form_post`) that the framework's callback (query string, session cookie) cannot receive, and the client secret is an ES256 JWT generated per request, while the framework sends the static `APPLE_CLIENT_SECRET`. Needs framework support first.
- **X / Twitter** (`twitter`): `socialiteproviders/twitter` is OAuth 1.0a, which the framework's OAuth 2.0 social login does not run.
- **Telegram** (`telegram`): the Login Widget is not an OAuth flow (an HTML widget and a signed query, `TELEGRAM_BOT_NAME`/`TELEGRAM_TOKEN`), so it does not fit the framework's driver.
- VKontakte's email address, Slack's classic mode, Facebook Limited Login and options listed above.
- The other ~270 SocialiteProviders (Okta, Keycloak, Auth0, Zoho, Instagram, Reddit, Steam, Bitbucket, Dropbox, PayPal, Shopify, Strava, TikTok, Zoom, …).

## License

MIT, keeping the original SocialiteProviders and Laravel Socialite copyrights. See [LICENSE.md](LICENSE.md).
