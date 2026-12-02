//! The Telegram Login Widget check, ported from `socialiteproviders/telegram`'s `user()`.

use laravel::auth::social;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::view::Html;
use laravel_socialite_providers::SocialiteProvidersServiceProvider;
use laravel_socialite_providers::telegram;
use serde_json::json;

const TOKEN: &str = "123456:ABC-bot-token";
const NOW: i64 = 1_800_000_000;
/// The signature of `FIELDS` with `TOKEN`, computed independently.
const HASH: &str = "363616f0ff417e6f8bea3e0d5bd627883303cca5b1074897ef21a66600e4dd3f";
const FIELDS: [(&str, &str); 6] = [
    ("id", "42"),
    ("first_name", "Pavel"),
    ("last_name", "Durov"),
    ("username", "durov"),
    ("photo_url", "https://t.me/i/userpic/durov.jpg"),
    ("auth_date", "1800000000"),
];

fn fields(hash: &str) -> Vec<(String, String)> {
    FIELDS
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .chain([("hash".to_owned(), hash.to_owned())])
        .collect()
}

fn without(key: &str) -> Vec<(String, String)> {
    fields(HASH).into_iter().filter(|(name, _)| name != key).collect()
}

#[test]
fn a_signed_login_returns_the_user() {
    let user = telegram::verify(fields(HASH), TOKEN, 86_400, NOW + 60).unwrap();

    assert_eq!(user.provider, "telegram");
    assert_eq!(user.id, "42");
    assert_eq!(user.nickname.as_deref(), Some("durov"));
    assert_eq!(user.name.as_deref(), Some("Pavel Durov"));
    assert_eq!(user.avatar.as_deref(), Some("https://t.me/i/userpic/durov.jpg"));
    assert!(user.email.is_none());
    assert_eq!(
        user.raw,
        json!({
            "id": "42",
            "first_name": "Pavel",
            "last_name": "Durov",
            "username": "durov",
            "photo_url": "https://t.me/i/userpic/durov.jpg",
        })
    );
}

#[test]
fn a_forged_or_tampered_login_is_refused() {
    let forged = HASH.replace('3', "4");
    assert!(matches!(
        telegram::verify(fields(&forged), TOKEN, 86_400, NOW),
        Err(social::Error::InvalidState)
    ));
    assert!(telegram::verify(fields(HASH), "another-bot-token", 86_400, NOW).is_err());

    let mut tampered = fields(HASH);
    tampered[0].1 = "43".to_owned();
    assert!(telegram::verify(tampered, TOKEN, 86_400, NOW).is_err());
}

#[test]
fn the_required_fields_are_validated() {
    for key in ["id", "auth_date", "hash"] {
        assert!(telegram::verify(without(key), TOKEN, 86_400, NOW).is_err(), "{key}");
    }
    assert!(telegram::verify(fields("abc"), TOKEN, 86_400, NOW).is_err());
}

#[test]
fn old_and_future_logins_are_refused() {
    assert!(telegram::verify(fields(HASH), TOKEN, 86_400, NOW + 86_400).is_ok());
    assert!(telegram::verify(fields(HASH), TOKEN, 86_400, NOW + 86_401).is_err());
    assert!(telegram::verify(fields(HASH), TOKEN, 60, NOW + 61).is_err());
    assert!(telegram::verify(fields(HASH), TOKEN, 86_400, NOW - 86_400).is_err());
    assert!(telegram::verify(fields(HASH), TOKEN, 86_400, NOW - 86_399).is_ok());
}

#[test]
fn the_name_falls_back_like_php() {
    let user = telegram::verify(
        [("id", "1"), ("auth_date", "0"), ("first_name", "Solo")]
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .into_iter()
            .chain([(
                "hash".to_owned(),
                // HMAC-SHA256 of "auth_date=0\nfirst_name=Solo\nid=1" with SHA-256("t").
                "42d72fa2c683ba0068679169841c0e4b8fb920e358c5293b4af724ff434b1955".to_owned(),
            )]),
        "t",
        86_400,
        0,
    )
    .unwrap();

    assert_eq!(user.nickname.as_deref(), Some("Solo"));
    assert_eq!(user.name.as_deref(), Some("Solo"));
    assert!(user.avatar.is_none());
}

async fn widget() -> Html {
    telegram::redirect()
}

async fn callback(request: Request) -> laravel::Result<Response> {
    let user = telegram::user(&request)?;

    Ok(Json(json!({ "id": user.id, "nickname": user.nickname, "name": user.name })).into_response())
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("TELEGRAM_BOT_NAME", "rivervo_bot"), ("TELEGRAM_TOKEN", TOKEN)])
        .with_providers(|providers| {
            providers.add(SocialiteProvidersServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/auth/telegram/redirect", widget);
                route.get("/auth/telegram/callback", callback);
            });
        })
}

#[tokio::test]
async fn the_widget_page_and_the_callback() {
    let app = configure().create();
    app.travel_to(Timestamp::from_second(NOW + 5).unwrap());
    app.scope(async || {
        let page = app.get("/auth/telegram/redirect").await;
        page.assert_ok();
        let html = page.text();
        assert!(html.starts_with("<!DOCTYPE html>"));
        assert!(html.contains(
            r#"<script async src="https://telegram.org/js/telegram-widget.js" data-telegram-login="rivervo_bot" data-size="large" data-userpic="false" data-auth-url="http://localhost/auth/telegram/callback" data-request-access="write"></script>"#
        ));

        let query: String = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(fields(HASH))
            .finish();
        app.get(format!("/auth/telegram/callback?{query}"))
            .await
            .assert_ok()
            .assert_exact_json(json!({ "id": "42", "nickname": "durov", "name": "Pavel Durov" }));

        app.get(format!("/auth/telegram/callback?{}", query.replace("durov", "evil")))
            .await
            .assert_forbidden();
    })
    .await;
}
