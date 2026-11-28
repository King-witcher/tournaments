//! Entrar com Discord (com PKCE), `/me` e sair.

use std::time::Duration;

use api::shared::Refused;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use redis::Cmd;
use serde_json::json;

use super::{
    CHALLENGE, OTHER_VERIFIER, STATE, VERIFIER, app, authorize, body_text, discord_user, do_login,
    exchange, gated_app, get, json_request, pair, provider_signup, send, send_json, session_key,
    set_cookie,
};
use crate::common::{self, err, redis};

#[tokio::test]
async fn without_config_is_503() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone(), None, false);
    let me = common::user(&db, "Ana").await;
    let (status, body) = authorize(&app, "discord", Some(&me.cookie), None).await;
    assert_eq!(
        (status, body),
        (
            StatusCode::SERVICE_UNAVAILABLE,
            err("auth.discord_not_configured")
        )
    );
    let (status, body, _) = exchange(&app, "discord", "login", None, VERIFIER).await;
    assert_eq!(
        (status, body),
        (
            StatusCode::SERVICE_UNAVAILABLE,
            err("auth.discord_not_configured")
        )
    );
}

#[tokio::test]
async fn a_closed_exit_answers_without_going_to_discord() {
    let (db, _lease) = crate::db::test_db().await;
    let wait = Duration::from_secs(1);
    let cases = [
        (
            Refused::Paused { retry_after: wait },
            StatusCode::SERVICE_UNAVAILABLE,
            "auth.discord_rate_limited",
        ),
        (
            Refused::Busy { retry_after: wait },
            StatusCode::TOO_MANY_REQUESTS,
            "auth.discord_busy",
        ),
    ];
    for (refused, status, code) in cases {
        let app = gated_app(db.clone(), refused);
        let (got, body, _) = exchange(&app, "discord", "login", None, VERIFIER).await;
        assert_eq!((got, body), (status, err(code)));
    }
}

#[tokio::test]
async fn the_status_says_whether_the_exit_is_paused() {
    let (db, _lease) = crate::db::test_db().await;
    let status = |app: Router| async move {
        let res = send(&app, get("/auth/discord/status", None)).await;
        assert_eq!(res.status(), StatusCode::OK);
        serde_json::from_str::<serde_json::Value>(&body_text(res).await).unwrap()
    };

    let free = status(app(db.clone(), None, true)).await;
    assert_eq!(free, json!({ "unstable": false, "retry_after_secs": 0 }));

    let wait = Duration::from_millis(1500);
    let paused = status(gated_app(db.clone(), Refused::Paused { retry_after: wait })).await;
    assert_eq!(paused, json!({ "unstable": true, "retry_after_secs": 2 }));

    // Fila cheia não é instabilidade.
    let busy = status(gated_app(db.clone(), Refused::Busy { retry_after: wait })).await;
    assert_eq!(busy, json!({ "unstable": false, "retry_after_secs": 0 }));
}

#[tokio::test]
async fn logins_from_an_ip_are_limited() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone(), None, true);
    let from_ip = |ip: &'static str| {
        let body = json!({ "code": "", "code_verifier": VERIFIER });
        let mut req = json_request(Method::POST, "/auth/discord/login", None, body);
        req.headers_mut()
            .insert("cf-connecting-ip", ip.parse().unwrap());
        send(&app, req)
    };
    for _ in 0..20 {
        assert_eq!(
            from_ip("203.0.113.7").await.status(),
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    assert_eq!(
        from_ip("203.0.113.7").await.status(),
        StatusCode::TOO_MANY_REQUESTS
    );
    assert_eq!(
        from_ip("203.0.113.8").await.status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

#[tokio::test]
async fn authorize_returns_the_discord_url_with_the_challenge() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone(), None, true);
    let me = common::user(&db, "Ana").await;
    let body = json!({ "state": STATE, "code_challenge": CHALLENGE });
    let res = send(
        &app,
        json_request(
            Method::POST,
            "/auth/discord/authorize",
            Some(&me.cookie),
            body,
        ),
    )
    .await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(
        res.headers().get(header::SET_COOKIE).is_none(),
        "o fluxo fica no Redis, não num cookie"
    );

    let body: serde_json::Value = serde_json::from_str(&body_text(res).await).unwrap();
    let url = body["url"].as_str().unwrap();
    assert!(
        url.starts_with("https://discord.com/oauth2/authorize?"),
        "{url}"
    );
    for part in [
        "response_type=code",
        "client_id=client-1",
        "scope=identify",
        &format!("state={STATE}"),
        &format!("code_challenge={CHALLENGE}"),
        "code_challenge_method=S256",
        // A página de callback do front.
        "redirect_uri=http%3A%2F%2Flocalhost%3A4001%2Fauth%2Fdiscord%2Fcallback",
    ] {
        assert!(url.contains(part), "{url} sem {part}");
    }
}

#[tokio::test]
async fn malformed_pkce_is_refused() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone(), Some(discord_user(None)), true);
    let me = common::user(&db, "Ana").await;
    let refused = (
        StatusCode::UNPROCESSABLE_ENTITY,
        err("request.invalid_body"),
    );
    for (state, challenge) in [
        ("curto", CHALLENGE),
        (STATE, &CHALLENGE[..42]),
        (STATE, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-c="),
    ] {
        let body = json!({ "state": state, "code_challenge": challenge });
        let uri = "/auth/discord/authorize";
        let (status, body, _) = send_json(&app, Method::POST, uri, Some(&me.cookie), body).await;
        assert_eq!((status, body), refused, "{state} {challenge}");
    }
    let body = json!({ "state": STATE });
    let (status, _, _) = send_json(
        &app,
        Method::POST,
        "/auth/discord/authorize",
        Some(&me.cookie),
        body,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    for verifier in [
        &VERIFIER[..42],
        "verifier com espaço e mais de quarenta e três",
    ] {
        let (status, body, _) = exchange(&app, "discord", "login", None, verifier).await;
        assert_eq!((status, body), refused, "{verifier}");
    }
    let body = json!({ "code": "", "code_verifier": VERIFIER });
    let (status, body, _) = send_json(&app, Method::POST, "/auth/discord/login", None, body).await;
    assert_eq!((status, body), refused);
}

#[tokio::test]
async fn login_errors_create_nothing() {
    let (db, _lease) = crate::db::test_db().await;
    let failed = (StatusCode::BAD_GATEWAY, err("auth.discord_failed"));

    // O code que saiu para outra aba (outro challenge) não serve.
    let ok_app = app(db.clone(), Some(discord_user(None)), true);
    let (status, body, session) = exchange(&ok_app, "discord", "login", None, OTHER_VERIFIER).await;
    assert_eq!((status, body), failed);
    assert_eq!(session, None);

    let failing = app(db.clone(), None, true);
    let (status, body, session) = exchange(&failing, "discord", "login", None, VERIFIER).await;
    assert_eq!((status, body), failed);
    assert_eq!(session, None);
    let n = sqlx::query_scalar!("select count(*) from users")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(n, Some(0));
}

#[tokio::test]
async fn a_new_discord_only_gets_an_account_by_accepting_the_terms() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone(), Some(discord_user(Some("hash1"))), true);
    let users = || async {
        sqlx::query_scalar!(r#"select count(*) as "n!" from users"#)
            .fetch_one(&db)
            .await
            .unwrap()
    };

    // Entrar não cria nada: só devolve o token e o nome que a conta teria.
    let (status, pending, session) = exchange(&app, "discord", "login", None, VERIFIER).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{pending}");
    assert_eq!(session, None);
    assert_eq!(pending["display_name"], "Quaker Global");
    assert_eq!(pending.as_object().unwrap().len(), 2, "{pending}");
    let token = &pending["signup_token"];
    let (_, other_tab, _) = exchange(&app, "discord", "login", None, VERIFIER).await;
    assert_eq!(users().await, 0);

    // Sem o aceite, nada; o token continua valendo.
    let (status, body, session) = provider_signup(&app, token, false).await;
    assert_eq!(
        (status, body, session),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            err("auth.terms_required"),
            None
        )
    );
    let body = json!({ "signup_token": token });
    let (status, body, _) =
        send_json(&app, Method::POST, "/auth/signup/provider", None, body).await;
    assert_eq!(
        (status, body),
        (StatusCode::UNPROCESSABLE_ENTITY, err("auth.terms_required"))
    );
    assert_eq!(users().await, 0);

    let (status, body, _) = provider_signup(&app, token, true).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["account_created"], true);
    let accepted = sqlx::query_scalar!("select terms_accepted_at from users")
        .fetch_one(&db)
        .await
        .unwrap();
    assert!(accepted.is_some(), "o aceite fica gravado");

    // O token vale uma vez, e um inventado, nenhuma.
    let expired = (StatusCode::GONE, err("auth.provider_signup_expired"), None);
    assert_eq!(provider_signup(&app, token, true).await, expired);
    assert_eq!(
        provider_signup(&app, &json!("inventado"), true).await,
        expired
    );
    assert_eq!(users().await, 1);

    // O token da outra aba, de antes de a conta nascer, entra nela.
    let (status, second, session) = provider_signup(&app, &other_tab["signup_token"], true).await;
    assert_eq!(status, StatusCode::CREATED, "{second}");
    assert!(session.is_some());
    assert_eq!(second["id"], body["id"]);
    assert_eq!(second["account_created"], false);
    assert_eq!(users().await, 1);
}

#[tokio::test]
async fn login_creates_user_identity_and_session() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone(), Some(discord_user(Some("hash1"))), true);
    let (_, pending, _) = exchange(&app, "discord", "login", None, VERIFIER).await;
    let body = json!({ "signup_token": pending["signup_token"], "accept_terms": true });
    let res = send(
        &app,
        json_request(Method::POST, "/auth/signup/provider", None, body),
    )
    .await;
    assert_eq!(res.status(), StatusCode::CREATED);
    let cookie = set_cookie(&res, "session").unwrap();
    for attr in ["HttpOnly", "SameSite=Lax", "Path=/", "Max-Age=2592000"] {
        assert!(cookie.contains(attr), "{cookie} sem {attr}");
    }
    let session = pair(&cookie);
    let body: serde_json::Value = serde_json::from_str(&body_text(res).await).unwrap();
    assert_eq!(body["display_name"], "Quaker Global");
    assert_eq!(body["deletion_cancelled"], false);
    assert_eq!(body["account_created"], true);

    let user = sqlx::query!("select id, display_name, avatar_url from users")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(body["id"], user.id);
    assert_eq!(user.display_name, "Quaker Global");
    assert_eq!(
        user.avatar_url.as_deref(),
        Some("https://cdn.discordapp.com/avatars/123/hash1.png")
    );
    let ident = sqlx::query!("select user_id, provider_user_id from user_identities")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(ident.user_id, user.id);
    assert_eq!(ident.provider_user_id, "123");

    // O Redis guarda a sessão pelo hash, nunca pelo token.
    let redis = redis(&db);
    let saved: String = redis
        .query(&Cmd::get(session_key(&redis, &session)))
        .await
        .unwrap();
    let saved: serde_json::Value = serde_json::from_str(&saved).unwrap();
    assert_eq!(saved["user_id"], user.id);
    let token = session.strip_prefix("session=").unwrap();
    let by_token: bool = redis
        .query(&Cmd::exists(redis.key(format_args!("session:{token}"))))
        .await
        .unwrap();
    assert!(!by_token);
}

#[tokio::test]
async fn second_login_reuses_user_and_updates_avatar() {
    let (db, _lease) = crate::db::test_db().await;
    let first = app(db.clone(), Some(discord_user(Some("old"))), true);
    let (_, body) = do_login(&first).await;
    assert_eq!(body["account_created"], true);
    let second = app(db.clone(), Some(discord_user(Some("new"))), true);
    let (session, body) = do_login(&second).await;
    assert_eq!(body["account_created"], false, "a conta já existia");

    let users = sqlx::query!("select avatar_url from users")
        .fetch_all(&db)
        .await
        .unwrap();
    assert_eq!(users.len(), 1);
    assert_eq!(
        users[0].avatar_url.as_deref(),
        Some("https://cdn.discordapp.com/avatars/123/new.png")
    );
    let idents = sqlx::query_scalar!("select count(*) from user_identities")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(idents, Some(1));
    let res = send(&second, get("/auth/sessions", Some(&session))).await;
    let sessions: serde_json::Value = serde_json::from_str(&body_text(res).await).unwrap();
    assert_eq!(sessions.as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn me_requires_valid_session() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone(), Some(discord_user(None)), true);

    let res = send(&app, get("/me", None)).await;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(body_text(res).await, r#"{"error":"auth.unauthenticated"}"#);

    let (session, _) = do_login(&app).await;
    let res = send(&app, get("/me", Some(&session))).await;
    assert_eq!(res.status(), StatusCode::OK);
    let json: serde_json::Value = serde_json::from_str(&body_text(res).await).unwrap();
    assert_eq!(json["display_name"], "Quaker Global");
    assert_eq!(json["locale"], "pt");
    assert!(json["avatar_url"].is_null());
    assert!(json["id"].is_i64());

    // A sessão expira sozinha no Redis, em 30 dias.
    let redis = redis(&db);
    let key = session_key(&redis, &session);
    let ttl: i64 = redis.query(&Cmd::ttl(&key)).await.unwrap();
    assert!((30 * 86_400 - 60..=30 * 86_400).contains(&ttl), "{ttl}");
}

#[tokio::test]
async fn logout_removes_session() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone(), Some(discord_user(None)), true);
    let (session, _) = do_login(&app).await;

    let post = |cookie: Option<&str>| {
        let mut b = Request::post("/auth/logout");
        if let Some(c) = cookie {
            b = b.header(header::COOKIE, c);
        }
        b.body(Body::empty()).unwrap()
    };

    let res = send(&app, post(Some(&session))).await;
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    assert!(set_cookie(&res, "session").unwrap().contains("Max-Age=0"));
    // Sai também do Redis, para não voltar no próximo boot.
    let redis = redis(&db);
    let left: bool = redis
        .query(&Cmd::exists(session_key(&redis, &session)))
        .await
        .unwrap();
    assert!(!left);

    let res = send(&app, get("/me", Some(&session))).await;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

    let res = send(&app, post(None)).await;
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
}
