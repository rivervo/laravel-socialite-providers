//! Each provider through Laravel Rust's social login: the redirect, the token exchange and the
//! profile mapping, against the HTTP client's fake. The expectations follow the PHP providers'
//! `getAuthUrl`, `getTokenUrl`, `getUserByToken` and `mapUserToObject`.

use std::collections::HashMap;

use laravel::auth::social::{self, Provider};
use laravel::foundation::ApplicationBuilder;
use laravel::http::Method;
use laravel::http::client;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel_socialite_providers::{Discord, SocialiteProvidersConfig, SocialiteProvidersServiceProvider};
use serde_json::{Value, json};
use url::Url;

const PROVIDERS: [&str; 12] = [
    "facebook",
    "linkedin",
    "discord",
    "gitlab",
    "slack",
    "twitch",
    "spotify",
    "yandex",
    "vkontakte",
    "azure",
    "twitter",
    "x",
];

async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    social::redirect(provider)
}

async fn callback(Params(provider): Params<Provider>) -> laravel::Result<Response> {
    let user = social::user(provider).await?;

    Ok(Json(json!({
        "provider": user.provider,
        "id": user.id,
        "name": user.name,
        "nickname": user.nickname,
        "email": user.email.as_ref().map(|email| &email.address),
        "verified_email": user.verified_email(),
        "avatar": user.avatar,
        "token": user.token.access,
        "raw": user.raw,
    }))
    .into_response())
}

fn configure() -> ApplicationBuilder {
    let envs: Vec<(String, String)> = PROVIDERS
        .iter()
        .flat_map(|name| {
            let prefix = name.to_uppercase();
            [
                (format!("{prefix}_CLIENT_ID"), format!("{name}-id")),
                (format!("{prefix}_CLIENT_SECRET"), format!("{name}-secret")),
            ]
        })
        .collect();

    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs(envs)
        .with_providers(|providers| {
            providers.add(SocialiteProvidersServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/auth/{provider}/redirect", redirect);
                route.get("/auth/{provider}/callback", callback);
            });
        })
}

/// Visits the redirect route, and returns its response, the authorization URL without its query,
/// and the query.
async fn start(app: &Application, provider: &str) -> (TestResponse, String, HashMap<String, String>) {
    let response = app.get(format!("/auth/{provider}/redirect")).await;
    let mut location = Url::parse(response.header("location").expect("the redirect has a location")).unwrap();
    let query = location.query_pairs().into_owned().collect();
    location.set_query(None);

    (response, location.to_string(), query)
}

/// Starts a login, checks its authorization URL and scopes, and finishes it with a code.
async fn login(app: &Application, provider: &str, authorize_url: &str, scope: &str) -> TestResponse {
    let (started, url, query) = start(app, provider).await;
    assert_eq!(url, authorize_url);
    assert_eq!(query["client_id"], format!("{provider}-id"));
    assert_eq!(query["scope"], scope);
    assert_eq!(
        query["redirect_uri"],
        format!("http://localhost/auth/{provider}/callback")
    );

    app.get(format!(
        "/auth/{provider}/callback?state={}&code=the-code",
        query["state"]
    ))
    .with_cookies_from(&started)
    .await
}

fn token(access_token: &str) -> Value {
    json!({ "access_token": access_token, "token_type": "Bearer", "expires_in": 3600 })
}

fn exchanged(request: &client::Request, token_url: &str, provider: &str) -> bool {
    request.method() == Method::POST
        && request.url() == token_url
        && request.data()["code"] == "the-code"
        && request.data()["client_id"] == format!("{provider}-id")
        && request.data()["client_secret"] == format!("{provider}-secret")
}

#[tokio::test]
async fn the_providers_are_registered_under_the_php_names() {
    let app = configure().create();
    app.scope(async || {
        for provider in PROVIDERS {
            let response = app.get(format!("/auth/{provider}/redirect")).await;
            response.assert_redirect();
        }
        app.get("/auth/myspace/redirect").await.assert_not_found();
    })
    .await;
}

#[tokio::test]
async fn facebook() {
    let app = configure().create();
    app.scope(async || {
        let user = json!({
            "id": "10158",
            "name": "Taylor Otwell",
            "email": "taylor@laravel.com",
            "picture": { "data": { "url": "https://platform-lookaside.fbsbx.com/taylor.jpg" } },
            "link": "https://facebook.com/taylor",
        });
        let http = client::fake()
            .with("graph.facebook.com/v23.0/oauth/access_token", token("fb-token"))
            .with("graph.facebook.com/v23.0/me*", user.clone())
            .prevent_stray_requests();

        login(&app, "facebook", "https://www.facebook.com/v23.0/dialog/oauth", "email")
            .await
            .assert_ok()
            .assert_exact_json(json!({
                "provider": "facebook",
                "id": "10158",
                "name": "Taylor Otwell",
                "nickname": null,
                "email": "taylor@laravel.com",
                "verified_email": null,
                "avatar": "https://platform-lookaside.fbsbx.com/taylor.jpg",
                "token": "fb-token",
                "raw": user,
            }));

        http.assert_sent(|request| {
            exchanged(
                request,
                "https://graph.facebook.com/v23.0/oauth/access_token",
                "facebook",
            )
        });
        http.assert_sent(|request| {
            let url = Url::parse(request.url()).unwrap();
            let query: HashMap<_, _> = url.query_pairs().into_owned().collect();
            url.path() == "/v23.0/me"
                && request.has_header("accept", "application/json")
                && query["access_token"] == "fb-token"
                && query["fields"] == "name,email,gender,verified,link,picture.width(1920)"
                && query["appsecret_proof"] == "513054f9a4176ac5f14c36436c3ed72ee531a6bce1cb0e1d4e311e48f2fa3ff4"
        });
    })
    .await;
}

#[tokio::test]
async fn linkedin() {
    let app = configure().create();
    app.scope(async || {
        let user = json!({
            "sub": "782bbtaQ",
            "name": "Taylor Otwell",
            "given_name": "Taylor",
            "family_name": "Otwell",
            "email": "taylor@laravel.com",
            "email_verified": true,
            "picture": "https://media.licdn.com/taylor.jpg",
        });
        let http = client::fake()
            .with("www.linkedin.com/oauth/v2/accessToken", token("li-token"))
            .with("api.linkedin.com/v2/userinfo*", user.clone())
            .prevent_stray_requests();

        login(
            &app,
            "linkedin",
            "https://www.linkedin.com/oauth/v2/authorization",
            "openid profile email",
        )
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "provider": "linkedin",
            "id": "782bbtaQ",
            "name": "Taylor Otwell",
            "nickname": null,
            "email": "taylor@laravel.com",
            "verified_email": "taylor@laravel.com",
            "avatar": "https://media.licdn.com/taylor.jpg",
            "token": "li-token",
            "raw": user,
        }));

        http.assert_sent(|request| {
            request
                .url()
                .starts_with("https://api.linkedin.com/v2/userinfo?projection=")
                && request.has_header("authorization", "Bearer li-token")
                && request.has_header("x-restli-protocol-version", "2.0.0")
        });
    })
    .await;
}

#[tokio::test]
async fn discord() {
    let app = configure().create();
    app.scope(async || {
        let user = json!({
            "id": "80351110224678912",
            "username": "nelly",
            "discriminator": "1337",
            "avatar": "a_8342729096ea3675442027381ff50dfe",
            "email": "nelly@discord.com",
            "verified": true,
        });
        let http = client::fake()
            .with("discord.com/api/oauth2/token", token("dc-token"))
            .with("discord.com/api/users/@me", user.clone())
            .prevent_stray_requests();

        let (_, _, query) = start(&app, "discord").await;
        assert_eq!(query["prompt"], "none");

        login(
            &app,
            "discord",
            "https://discord.com/api/oauth2/authorize",
            "identify email",
        )
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "provider": "discord",
            "id": "80351110224678912",
            "name": "nelly",
            "nickname": "nelly#1337",
            "email": "nelly@discord.com",
            "verified_email": "nelly@discord.com",
            "avatar": "https://cdn.discordapp.com/avatars/80351110224678912/a_8342729096ea3675442027381ff50dfe.gif",
            "token": "dc-token",
            "raw": user,
        }));

        http.assert_sent(|request| exchanged(request, "https://discord.com/api/oauth2/token", "discord"));
    })
    .await;
}

#[tokio::test]
async fn discord_avatar_settings_new_usernames_and_consent() {
    let app = configure()
        .with_config(|config, _| {
            let settings = config.section_mut::<SocialiteProvidersConfig>();
            settings.discord_allow_gif_avatars = false;
            settings.discord_avatar_default_extension = "webp".to_owned();
        })
        .with_services(|app| {
            app.social()
                .extend("discord-consent", |config| Discord::new(config).with_consent());
        })
        .with_envs([
            ("DISCORD_CONSENT_CLIENT_ID", "discord-consent-id"),
            ("DISCORD_CONSENT_CLIENT_SECRET", "discord-consent-secret"),
        ])
        .create();
    app.scope(async || {
        let _http = client::fake()
            .with("discord.com/api/oauth2/token", token("dc-token"))
            .with(
                "discord.com/api/users/@me",
                json!({ "id": "1", "username": "nelly", "discriminator": "0", "avatar": "a_1", "email": "nelly@discord.com", "verified": false }),
            )
            .prevent_stray_requests();

        let (_, _, query) = start(&app, "discord-consent").await;
        assert!(!query.contains_key("prompt"));

        let response = login(&app, "discord", "https://discord.com/api/oauth2/authorize", "identify email").await;
        response.assert_ok();
        let profile: Value = response.json();
        assert_eq!(profile["nickname"], "nelly");
        assert_eq!(profile["avatar"], "https://cdn.discordapp.com/avatars/1/a_1.webp");
        assert_eq!(profile["verified_email"], Value::Null);
    })
    .await;
}

#[tokio::test]
async fn gitlab() {
    let app = configure().create();
    app.scope(async || {
        let user = json!({
            "id": 1,
            "username": "john_smith",
            "name": "John Smith",
            "email": "john@example.com",
            "avatar_url": "https://gitlab.com/uploads/john.png",
        });
        let http = client::fake()
            .with("gitlab.com/oauth/token", token("gl-token"))
            .with("gitlab.com/api/v4/user", user.clone())
            .prevent_stray_requests();

        login(&app, "gitlab", "https://gitlab.com/oauth/authorize", "read_user")
            .await
            .assert_ok()
            .assert_exact_json(json!({
                "provider": "gitlab",
                "id": "1",
                "name": "John Smith",
                "nickname": "john_smith",
                "email": "john@example.com",
                "verified_email": null,
                "avatar": "https://gitlab.com/uploads/john.png",
                "token": "gl-token",
                "raw": user,
            }));

        http.assert_sent(|request| exchanged(request, "https://gitlab.com/oauth/token", "gitlab"));
    })
    .await;
}

#[tokio::test]
async fn gitlab_self_hosted() {
    let app = configure()
        .with_config(|config, _| {
            config.section_mut::<SocialiteProvidersConfig>().gitlab_instance_uri =
                "https://git.example.com/".to_owned();
        })
        .create();
    app.scope(async || {
        let _http = client::fake()
            .with("git.example.com/oauth/token", token("gl-token"))
            .with("git.example.com/api/v4/user", json!({ "id": 7, "username": "jo" }))
            .prevent_stray_requests();

        login(&app, "gitlab", "https://git.example.com/oauth/authorize", "read_user")
            .await
            .assert_ok();
    })
    .await;
}

#[tokio::test]
async fn slack() {
    let app = configure().create();
    app.scope(async || {
        let user = json!({
            "ok": true,
            "sub": "U0R7JM",
            "https://slack.com/team_id": "T0R7GR",
            "email": "krane@slack-corp.com",
            "email_verified": true,
            "name": "krane",
            "picture": "https://secure.gravatar.com/krane.jpg",
        });
        let http = client::fake()
            .with("slack.com/api/openid.connect.token", token("xoxp-token"))
            .with("slack.com/api/openid.connect.userInfo", user.clone())
            .prevent_stray_requests();

        login(
            &app,
            "slack",
            "https://slack.com/openid/connect/authorize",
            "openid email profile",
        )
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "provider": "slack",
            "id": "U0R7JM",
            "name": "krane",
            "nickname": null,
            "email": "krane@slack-corp.com",
            "verified_email": "krane@slack-corp.com",
            "avatar": "https://secure.gravatar.com/krane.jpg",
            "token": "xoxp-token",
            "raw": user,
        }));

        http.assert_sent(|request| exchanged(request, "https://slack.com/api/openid.connect.token", "slack"));
    })
    .await;
}

#[tokio::test]
async fn twitch() {
    let app = configure().create();
    app.scope(async || {
        let user = json!({
            "id": "141981764",
            "login": "twitchdev",
            "display_name": "TwitchDev",
            "profile_image_url": "https://static-cdn.jtvnw.net/twitchdev.png",
            "email": "not-real@email.com",
        });
        let http = client::fake()
            .with("id.twitch.tv/oauth2/token", token("tw-token"))
            .with("api.twitch.tv/helix/users", json!({ "data": [user] }))
            .prevent_stray_requests();

        login(
            &app,
            "twitch",
            "https://id.twitch.tv/oauth2/authorize",
            "user:read:email",
        )
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "provider": "twitch",
            "id": "141981764",
            "name": "TwitchDev",
            "nickname": "TwitchDev",
            "email": "not-real@email.com",
            "verified_email": null,
            "avatar": "https://static-cdn.jtvnw.net/twitchdev.png",
            "token": "tw-token",
            "raw": user,
        }));

        http.assert_sent(|request| {
            request.url() == "https://api.twitch.tv/helix/users"
                && request.has_header("client-id", "twitch-id")
                && request.has_header("authorization", "Bearer tw-token")
        });
    })
    .await;
}

#[tokio::test]
async fn spotify() {
    let app = configure().create();
    app.scope(async || {
        let user = json!({
            "id": "wizzler",
            "display_name": "JM Wizzler",
            "email": "email@example.com",
            "href": "https://api.spotify.com/v1/users/wizzler",
            "images": [{ "url": "https://i.scdn.co/image/wizzler.jpg" }],
        });
        let _http = client::fake()
            .with("accounts.spotify.com/api/token", token("sp-token"))
            .with("api.spotify.com/v1/me", user.clone())
            .prevent_stray_requests();

        login(&app, "spotify", "https://accounts.spotify.com/authorize", "")
            .await
            .assert_ok()
            .assert_exact_json(json!({
                "provider": "spotify",
                "id": "wizzler",
                "name": "JM Wizzler",
                "nickname": null,
                "email": "email@example.com",
                "verified_email": null,
                "avatar": "https://i.scdn.co/image/wizzler.jpg",
                "token": "sp-token",
                "raw": user,
            }));
    })
    .await;
}

#[tokio::test]
async fn yandex() {
    let app = configure().create();
    app.scope(async || {
        let user = json!({
            "id": "1000034426",
            "login": "ivan",
            "real_name": "Ivan Ivanov",
            "default_email": "ivan@yandex.ru",
            "default_avatar_id": "131652443",
        });
        let http = client::fake()
            .with("oauth.yandex.ru/token", token("ya-token"))
            .with("login.yandex.ru/info*", user.clone())
            .prevent_stray_requests();

        login(&app, "yandex", "https://oauth.yandex.ru/authorize", "")
            .await
            .assert_ok()
            .assert_exact_json(json!({
                "provider": "yandex",
                "id": "1000034426",
                "name": "Ivan Ivanov",
                "nickname": "ivan",
                "email": "ivan@yandex.ru",
                "verified_email": null,
                "avatar": "https://avatars.yandex.net/get-yapic/131652443/islands-200",
                "token": "ya-token",
                "raw": user,
            }));

        http.assert_sent(|request| request.url() == "https://login.yandex.ru/info?format=json");
    })
    .await;
}

#[tokio::test]
async fn vkontakte() {
    let app = configure().create();
    app.scope(async || {
        let user = json!({
            "id": 210700286,
            "first_name": "Lindsey",
            "last_name": "Stirling",
            "screen_name": "lindseystirling",
            "photo_200": "https://sun9-1.userapi.com/lindsey.jpg",
        });
        let http = client::fake()
            .with(
                "oauth.vk.ru/access_token",
                json!({ "access_token": "vk-token", "expires_in": 86400, "user_id": 210700286, "email": "lindsey@vk.com" }),
            )
            .with("api.vk.ru/method/users.get*", json!({ "response": [user] }))
            .prevent_stray_requests();

        login(&app, "vkontakte", "https://oauth.vk.ru/authorize", "email")
            .await
            .assert_ok()
            .assert_exact_json(json!({
                "provider": "vkontakte",
                "id": "210700286",
                "name": "Lindsey Stirling",
                "nickname": "lindseystirling",
                "email": null,
                "verified_email": null,
                "avatar": "https://sun9-1.userapi.com/lindsey.jpg",
                "token": "vk-token",
                "raw": user,
            }));

        http.assert_sent(|request| {
            let url = Url::parse(request.url()).unwrap();
            let query: HashMap<_, _> = url.query_pairs().into_owned().collect();
            url.path() == "/method/users.get"
                && query["access_token"] == "vk-token"
                && query["fields"] == "id,email,first_name,last_name,screen_name,photo_200"
                && query["lang"] == "en"
                && query["v"] == "5.199"
        });
    })
    .await;
}

#[tokio::test]
async fn vkontakte_rejects_a_response_without_a_user() {
    let app = configure().create();
    app.scope(async || {
        let _http = client::fake()
            .with("oauth.vk.ru/access_token", token("vk-token"))
            .with("api.vk.ru/method/users.get*", json!({ "error": { "error_code": 5 } }))
            .prevent_stray_requests();

        login(&app, "vkontakte", "https://oauth.vk.ru/authorize", "email")
            .await
            .assert_status(502);
    })
    .await;
}

#[tokio::test]
async fn azure() {
    let app = configure()
        .with_envs([("AZURE_TENANT_ID", "contoso.onmicrosoft.com")])
        .create();
    app.scope(async || {
        let user = json!({
            "id": "87d349ed-44d7-43e1-9a83-5f2406dee5bd",
            "displayName": "Adele Vance",
            "userPrincipalName": "AdeleV@contoso.com",
            "mail": "adele.vance@contoso.com",
        });
        let http = client::fake()
            .with(
                "login.microsoftonline.com/contoso.onmicrosoft.com/oauth2/v2.0/token",
                token("az-token"),
            )
            .with("graph.microsoft.com/v1.0/me", user.clone())
            .prevent_stray_requests();

        login(
            &app,
            "azure",
            "https://login.microsoftonline.com/contoso.onmicrosoft.com/oauth2/v2.0/authorize",
            "User.Read",
        )
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "provider": "azure",
            "id": "87d349ed-44d7-43e1-9a83-5f2406dee5bd",
            "name": "Adele Vance",
            "nickname": null,
            "email": "AdeleV@contoso.com",
            "verified_email": null,
            "avatar": null,
            "token": "az-token",
            "raw": user,
        }));

        http.assert_sent(|request| {
            exchanged(
                request,
                "https://login.microsoftonline.com/contoso.onmicrosoft.com/oauth2/v2.0/token",
                "azure",
            )
        });
    })
    .await;
}

async fn x_driver(provider: &str, authorize_url: &str, api: &str) {
    let app = configure().create();
    app.scope(async || {
        let user = json!({
            "id": "2244994945",
            "name": "X Dev",
            "username": "XDevelopers",
            "profile_image_url": "https://pbs.twimg.com/profile_images/xdev.jpg",
            "confirmed_email": "dev@x.com",
        });
        let token_url = format!("{api}/2/oauth2/token");
        let http = client::fake()
            .with(token_url.trim_start_matches("https://"), token("x-token"))
            .with(
                &format!("{}/2/users/me*", api.trim_start_matches("https://")),
                json!({ "data": user }),
            )
            .prevent_stray_requests();

        login(&app, provider, authorize_url, "users.read users.email tweet.read")
            .await
            .assert_ok()
            .assert_exact_json(json!({
                "provider": provider,
                "id": "2244994945",
                "name": "X Dev",
                "nickname": "XDevelopers",
                "email": "dev@x.com",
                "verified_email": "dev@x.com",
                "avatar": "https://pbs.twimg.com/profile_images/xdev.jpg",
                "token": "x-token",
                "raw": user,
            }));

        http.assert_sent(|request| exchanged(request, &token_url, provider));
        http.assert_sent(|request| {
            request.url() == format!("{api}/2/users/me?user.fields=profile_image_url%2Cconfirmed_email")
                && request.has_header("authorization", "Bearer x-token")
        });
    })
    .await;
}

#[tokio::test]
async fn twitter_oauth_2() {
    x_driver(
        "twitter",
        "https://twitter.com/i/oauth2/authorize",
        "https://api.twitter.com",
    )
    .await;
}

#[tokio::test]
async fn x() {
    x_driver("x", "https://x.com/i/oauth2/authorize", "https://api.x.com").await;
}

#[test]
fn azure_logout_url() {
    let config = laravel::config::Config::default();
    let azure = laravel_socialite_providers::Azure::new(&config);

    assert_eq!(
        azure.logout_url(None),
        "https://login.microsoftonline.com/common/oauth2/logout"
    );
    assert_eq!(
        azure.logout_url(Some("https://example.com/bye now")),
        "https://login.microsoftonline.com/common/oauth2/logout?post_logout_redirect_uri=https%3A%2F%2Fexample.com%2Fbye+now"
    );
}
