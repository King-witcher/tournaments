//! Registro de auditoria dos eventos de conta (`account.*`): o que cada
//! caminho grava, lido como a pessoa lê (`GET /me/activity`), com o IP e o
//! navegador do pedido. Quem vê o quê, filtros e cursor ficam em `base`.

use std::sync::atomic::{AtomicU8, Ordering};

use api::mail::Email;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use chrono::{Duration, Utc};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

use super::recorded;
use crate::auth::{
    CHALLENGE, STATE, VERIFIER, add_discord, discord_user, google_user, providers_app, set_email,
    skip_cooldown,
};
use crate::common::{User, app, app_from, get, link_token, mailbox, state, user};
use crate::feedback::superadmin;
use crate::images::{app_with_bucket, put_to_bucket, request};

const PASSWORD: &str = "senha forte 1";
const NEW_PASSWORD: &str = "senha nova 22";
const AGENT: &str = "Navegador/1";
/// Os IPs dos pedidos: um por pedido, para os limites de email por IP não
/// pesarem.
const NETWORK: &str = "203.0.113.";

/// Requisição com o navegador e um IP de `NETWORK` (o cabeçalho do
/// Cloudflare). `Null` vai sem corpo. Devolve status, corpo e o cookie
/// `session=..` criado, se houver.
async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    cookie: Option<&str>,
    body: Value,
) -> (StatusCode, Value, Option<String>) {
    static NEXT: AtomicU8 = AtomicU8::new(1);
    let ip = format!("{NETWORK}{}", NEXT.fetch_add(1, Ordering::Relaxed));
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::USER_AGENT, AGENT)
        .header("cf-connecting-ip", ip);
    if let Some(cookie) = cookie {
        req = req.header(header::COOKIE, cookie);
    }
    let req = if body.is_null() {
        req.body(Body::empty())
    } else {
        req.header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
    }
    .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let session = res
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_owned())
        .find(|c| c.starts_with("session=") && c.len() > "session=".len());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, json, session)
}

/// A conta que acabou de entrar, com a sessão da resposta.
fn signed_in((status, body, session): (StatusCode, Value, Option<String>)) -> User {
    assert!(status.is_success(), "{status}: {body}");
    User {
        id: body["id"].as_i64().unwrap(),
        cookie: session.expect("sem sessão"),
    }
}

fn email_of(name: &str) -> String {
    format!("{}@example.com", name.to_lowercase())
}

/// O cadastro com senha, confirmado pelo link.
async fn signup(app: &Router, db: &PgPool, name: &str) -> User {
    let body = json!({ "accept_terms": true, "display_name": name, "password": PASSWORD, "email": email_of(name) });
    let (status, body, _) = send(app, Method::POST, "/auth/signup", None, body).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    let token = link_token(&mail_to(db, &email_of(name)).await);
    let body = json!({ "token": token });
    signed_in(send(app, Method::POST, "/auth/signup/confirm", None, body).await)
}

async fn login(app: &Router, email: &str, password: &str) -> (StatusCode, Value, Option<String>) {
    let body = json!({ "email": email, "password": password });
    send(app, Method::POST, "/auth/login", None, body).await
}

/// O próximo email para `address` (os avisos aos outros endereços ficam para
/// trás).
async fn mail_to(db: &PgPool, address: &str) -> Email {
    loop {
        let email = mailbox(db).next().await;
        if email.to == address {
            return email;
        }
    }
}

/// O código de 6 dígitos de um email.
fn code_of(email: &Email) -> String {
    email
        .text
        .lines()
        .find(|line| line.len() == 6 && line.bytes().all(|b| b.is_ascii_digit()))
        .expect("email sem código")
        .to_owned()
}

/// A atividade da conta (`/me/activity`), da mais nova. Todo evento de pessoa
/// tem o IP e o navegador do pedido.
async fn activity(app: &Router, who: &User) -> Vec<Value> {
    let (status, page) = get(app, "/me/activity", who).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let items = page["items"].as_array().unwrap().clone();
    for item in &items {
        assert_eq!(item["target"]["id"], who.id, "{item}");
        if item["origin"] == "user" {
            let ip = item["ip"]
                .as_str()
                .unwrap_or_else(|| panic!("sem IP: {item}"));
            assert!(ip.starts_with(NETWORK), "{item}");
            assert_eq!(item["user_agent"], AGENT, "{item}");
        }
    }
    items
}

/// `(action, details)` de cada evento.
fn summary(items: &[Value]) -> Vec<(String, Value)> {
    items
        .iter()
        .map(|i| {
            (
                i["action"].as_str().unwrap().to_owned(),
                i["details"].clone(),
            )
        })
        .collect()
}

fn ev(action: &str, details: Value) -> (String, Value) {
    (format!("account.{action}"), details)
}

/// O começo de toda conta do cadastro: criada pela senha, entrou pelo link.
fn signed_up() -> [(String, Value); 2] {
    [
        ev("signed_in", json!({ "method": "email_link" })),
        ev("created", json!({ "method": "password" })),
    ]
}

#[tokio::test]
async fn signing_up_records_the_account_and_the_first_sign_in() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let rapha = signup(&app, &db, "Rapha").await;
    assert_eq!(summary(&activity(&app, &rapha).await), signed_up());
    let item = &activity(&app, &rapha).await[1];
    assert_eq!(
        (&item["origin"], &item["actor"]["user_id"]),
        (&json!("user"), &json!(rapha.id))
    );

    // Pelo código, a entrada diz o código.
    let body = json!({ "accept_terms": true, "display_name": "Bia", "password": PASSWORD, "email": email_of("Bia") });
    let (status, _, _) = send(&app, Method::POST, "/auth/signup", None, body).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let code = code_of(&mail_to(&db, &email_of("Bia")).await);
    let body = json!({ "email": email_of("Bia"), "code": code });
    let bia = signed_in(send(&app, Method::POST, "/auth/signup/code", None, body).await);
    assert_eq!(
        summary(&activity(&app, &bia).await),
        [
            ev("signed_in", json!({ "method": "email_code" })),
            ev("created", json!({ "method": "password" })),
        ]
    );
}

#[tokio::test]
async fn wrong_passwords_are_recorded_only_on_accounts_that_exist() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let rapha = signup(&app, &db, "Rapha").await;
    let before = recorded(&db).await.len();
    // Sem conta, nada grava.
    let (status, _, _) = login(&app, "ninguem@example.com", "senha errada 1").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(recorded(&db).await.len(), before);

    let (status, _, _) = login(&app, "rapha@example.com", "senha errada 1").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, body, _) = login(&app, "rapha@example.com", PASSWORD).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let items = activity(&app, &rapha).await;
    let [signed, failed, ..] = &items[..] else {
        panic!("{items:?}")
    };
    assert_eq!(
        summary(&items[..2]),
        [
            ev("signed_in", json!({ "method": "password" })),
            ev("sign_in_failed", json!({ "method": "password" })),
        ]
    );
    // Quem errou não se sabe; quem acertou é a conta.
    assert_eq!(
        (&failed["actor"], &failed["origin"]),
        (&Value::Null, &json!("user"))
    );
    assert_eq!(signed["actor"]["user_id"], rapha.id);

    // Só a dona e o superadmin veem.
    let other = user(&db, "Zé").await;
    assert!(activity(&app, &other).await.is_empty());
    let root = superadmin(&db, "Root").await;
    let uri = format!(
        "/admin/audit?person={}&action=account.sign_in_failed",
        rapha.id
    );
    let (_, page) = get(&app, &uri, &root).await;
    assert_eq!(page["items"].as_array().unwrap().len(), 1);

    // O limite de tentativas barra antes do registro: o acerto zerou a conta,
    // 5 erros passam e o 6º é recusado sem conferir nem gravar.
    for _ in 0..5 {
        let (status, _, _) = login(&app, "rapha@example.com", "senha errada 1").await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    let (status, _, _) = login(&app, "rapha@example.com", "senha errada 1").await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    let failures = recorded(&db)
        .await
        .into_iter()
        .filter(|(action, ..)| action == "account.sign_in_failed")
        .count();
    assert_eq!(failures, 6);
}

/// Pede o email de entrar e o devolve.
async fn email_login(app: &Router, db: &PgPool, address: &str) -> Email {
    skip_cooldown(db, address).await;
    let body = json!({ "email": address });
    let (status, _, _) = send(app, Method::POST, "/auth/email/login", None, body).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    mail_to(db, address).await
}

#[tokio::test]
async fn entering_by_email_records_the_method_and_the_new_password() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    signup(&app, &db, "Rapha").await;
    let address = email_of("Rapha");

    let mail = email_login(&app, &db, &address).await;
    let body = json!({ "token": link_token(&mail) });
    signed_in(send(&app, Method::POST, "/auth/email/login/confirm", None, body).await);
    // Pelo código, com a senha nova: a de antes é trocada.
    let code = code_of(&email_login(&app, &db, &address).await);
    let body = json!({ "email": address, "code": code, "password": NEW_PASSWORD });
    // A senha nova encerra as sessões de antes.
    let rapha = signed_in(send(&app, Method::POST, "/auth/email/login/code", None, body).await);
    let code = json!({ "method": "email_code" });
    let expected = [
        [
            ev("signed_in", code.clone()),
            ev("password_changed", code),
            ev("signed_in", json!({ "method": "email_link" })),
        ]
        .as_slice(),
        &signed_up(),
    ]
    .concat();
    assert_eq!(summary(&activity(&app, &rapha).await), expected);

    // Na conta sem senha, a senha é criada.
    let ze = user(&db, "Zé").await;
    set_email(&db, ze.id, "ze@example.com").await;
    let mail = email_login(&app, &db, "ze@example.com").await;
    let body = json!({ "token": link_token(&mail), "password": NEW_PASSWORD });
    let ze = signed_in(send(&app, Method::POST, "/auth/email/login/confirm", None, body).await);
    let link = json!({ "method": "email_link" });
    assert_eq!(
        summary(&activity(&app, &ze).await),
        [ev("signed_in", link.clone()), ev("password_set", link)]
    );
}

#[tokio::test]
async fn discord_and_google_record_the_new_account_and_each_sign_in() {
    let (db, _lease) = crate::db::test_db().await;
    let app = providers_app(
        db.clone(),
        Some(discord_user(None)),
        Some(google_user("Gui")),
        true,
    );
    // A primeira entrada só devolve o token; a conta nasce com o aceite dos termos.
    let enter = async |provider: &str| {
        let body = json!({ "code": "abc", "code_verifier": VERIFIER });
        let uri = format!("/auth/{provider}/login");
        let (status, body, session) = send(&app, Method::POST, &uri, None, body).await;
        if status == StatusCode::OK {
            return signed_in((status, body, session));
        }
        let body = json!({ "signup_token": body["signup_token"], "accept_terms": true });
        signed_in(send(&app, Method::POST, "/auth/signup/provider", None, body).await)
    };
    let first = enter("discord").await;
    let again = enter("discord").await;
    assert_eq!(first.id, again.id);
    let discord = json!({ "method": "discord" });
    assert_eq!(
        summary(&activity(&app, &again).await),
        [
            ev("signed_in", discord.clone()),
            ev("signed_in", discord.clone()),
            ev("created", discord),
        ]
    );

    let gui = enter("google").await;
    let google = json!({ "method": "google" });
    assert_eq!(
        summary(&activity(&app, &gui).await),
        [ev("signed_in", google.clone()), ev("created", google)]
    );
}

#[tokio::test]
async fn linking_and_unlinking_a_provider() {
    let (db, _lease) = crate::db::test_db().await;
    let app = providers_app(db.clone(), Some(discord_user(None)), None, true);
    let rapha = signup(&app, &db, "Rapha").await;
    let cookie = Some(rapha.cookie.as_str());
    let body = json!({ "state": STATE, "code_challenge": CHALLENGE, "current_password": PASSWORD });
    let (status, body, _) = send(&app, Method::POST, "/auth/discord/authorize", cookie, body).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let body = json!({ "code": "abc", "code_verifier": VERIFIER });
    let (status, body, _) = send(&app, Method::POST, "/auth/discord/link", cookie, body).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let body = json!({ "current_password": PASSWORD });
    let (status, body, _) = send(&app, Method::DELETE, "/auth/discord", cookie, body).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let discord = json!({ "provider": "discord" });
    let expected = [
        [
            ev("identity_unlinked", discord.clone()),
            ev("identity_linked", discord),
        ]
        .as_slice(),
        &signed_up(),
    ]
    .concat();
    assert_eq!(summary(&activity(&app, &rapha).await), expected);
}

#[tokio::test]
async fn the_administration_link_changes_the_email_and_enters() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let root = superadmin(&db, "Root").await;
    let rapha = signup(&app, &db, "Rapha").await;
    let before = recorded(&db).await.len();
    // O pedido do superadmin não muda nada sozinho: não grava.
    let uri = format!("/admin/accounts/{}/email", rapha.id);
    let body = json!({ "email": "novo@example.com" });
    let (status, body, _) = send(&app, Method::POST, &uri, Some(&root.cookie), body).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    assert_eq!(recorded(&db).await.len(), before);

    let token = link_token(&mail_to(&db, "novo@example.com").await);
    let body = json!({ "token": token, "password": NEW_PASSWORD });
    let rapha = signed_in(send(&app, Method::POST, "/auth/email/grant/confirm", None, body).await);
    let grant = json!({ "method": "email_grant" });
    let items = activity(&app, &rapha).await;
    let expected = [
        [
            ev("signed_in", grant.clone()),
            ev("password_changed", grant),
            ev(
                "email_changed",
                json!({ "state": "changed", "method": "email_grant" }),
            ),
        ]
        .as_slice(),
        &signed_up(),
    ]
    .concat();
    assert_eq!(summary(&items), expected);
    // O endereço nunca vai ao registro.
    assert!(!Value::Array(items).to_string().contains('@'));
}

#[tokio::test]
async fn ending_sessions_from_the_list_but_not_signing_out() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let rapha = signup(&app, &db, "Rapha").await;
    let cookie = Some(rapha.cookie.as_str());
    let address = email_of("Rapha");
    login(&app, &address, PASSWORD).await.2.unwrap();
    login(&app, &address, PASSWORD).await.2.unwrap();
    let (_, sessions) = get(&app, "/auth/sessions", &rapha).await;
    let other = sessions
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["current"] == false)
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();

    let uri = format!("/auth/sessions/{other}");
    let (status, _, _) = send(&app, Method::DELETE, &uri, cookie, Value::Null).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _, _) = send(&app, Method::DELETE, "/auth/sessions", cookie, Value::Null).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    // Sem outra sessão, encerrar as outras não muda nada.
    let (status, _, _) = send(&app, Method::DELETE, "/auth/sessions", cookie, Value::Null).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let items = activity(&app, &rapha).await;
    assert_eq!(
        summary(&items[..2]),
        [
            ev("session_revoked", json!({ "all": true })),
            ev("session_revoked", json!({ "all": false })),
        ]
    );

    // Sair não grava.
    let before = recorded(&db).await.len();
    let (status, _, _) = send(&app, Method::POST, "/auth/logout", cookie, Value::Null).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(recorded(&db).await.len(), before);
}

#[tokio::test]
async fn creating_changing_and_removing_the_password() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let rapha = signup(&app, &db, "Rapha").await;
    // Com o Discord, a conta sem senha não fica só com o email.
    add_discord(&db, rapha.id).await;
    let cookie = Some(rapha.cookie.as_str());
    let body = json!({ "current_password": PASSWORD, "password": NEW_PASSWORD });
    let (status, body, _) = send(&app, Method::PATCH, "/auth/password", cookie, body).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let body = json!({ "current_password": NEW_PASSWORD });
    let (status, body, _) = send(&app, Method::DELETE, "/auth/password", cookie, body).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let body = json!({ "password": PASSWORD });
    let (status, body, _) = send(&app, Method::POST, "/auth/password", cookie, body).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");

    let expected = [
        [
            ev("password_set", json!({})),
            ev("password_removed", json!({})),
            ev("password_changed", json!({})),
        ]
        .as_slice(),
        &signed_up(),
    ]
    .concat();
    assert_eq!(summary(&activity(&app, &rapha).await), expected);
}

#[tokio::test]
async fn changing_and_removing_the_email_without_the_address() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let rapha = signup(&app, &db, "Rapha").await;
    let cookie = Some(rapha.cookie.as_str());
    // Pelo link, que abre sem login.
    let body = json!({ "email": "outro@example.com", "current_password": PASSWORD });
    let (status, body, _) = send(&app, Method::PUT, "/auth/email", cookie, body).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    let body = json!({ "token": link_token(&mail_to(&db, "outro@example.com").await) });
    let (status, _, _) = send(&app, Method::POST, "/auth/email/confirm", None, body).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    // Pelo código.
    let body = json!({ "email": "mais@example.com", "current_password": PASSWORD });
    let (status, body, _) = send(&app, Method::PUT, "/auth/email", cookie, body).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    let body = json!({ "code": code_of(&mail_to(&db, "mais@example.com").await) });
    let (status, _, _) = send(&app, Method::POST, "/auth/email/code", cookie, body).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let items = activity(&app, &rapha).await;
    let changed = |method| json!({ "state": "changed", "method": method });
    assert_eq!(
        summary(&items[..2]),
        [
            ev("email_changed", changed("email_code")),
            ev("email_changed", changed("email_link")),
        ]
    );
    assert!(!Value::Array(items).to_string().contains('@'));

    // Tirar: a conta entra pelo Discord, sem senha.
    let ze = user(&db, "Zé").await;
    add_discord(&db, ze.id).await;
    set_email(&db, ze.id, "ze@example.com").await;
    let cookie = Some(ze.cookie.as_str());
    let (status, body, _) = send(&app, Method::DELETE, "/auth/email", cookie, Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        summary(&activity(&app, &ze).await),
        [ev("email_changed", json!({ "state": "removed" }))]
    );
}

#[tokio::test]
async fn the_profile_name_and_photo() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, _state, _s3, ana) = app_with_bucket(&db).await;
    let cookie = Some(ana.cookie.as_str());
    for _ in 0..2 {
        // A segunda vez, o mesmo nome não muda nada.
        let body = json!({ "display_name": " Aninha " });
        let (status, body, _) = send(&app, Method::PATCH, "/me", cookie, body).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let (status, upload) = request(&app, &ana, "/me/avatar", 1000).await;
    assert_eq!(status, StatusCode::CREATED, "{upload}");
    assert_eq!(put_to_bucket(&upload, vec![7; 1000]).await, StatusCode::OK);
    let uri = format!("/me/avatar/uploads/{}/attach", upload["id"]);
    let (status, body, _) = send(&app, Method::POST, &uri, cookie, Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    for _ in 0..2 {
        // Sem foto, tirar não muda nada.
        let (status, _, _) = send(&app, Method::DELETE, "/me/avatar", cookie, Value::Null).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }

    let items = activity(&app, &ana).await;
    let changes: Vec<(&str, &Value)> = items
        .iter()
        .map(|i| (i["action"].as_str().unwrap(), &i["changes"]))
        .collect();
    let avatar = json!({ "avatar": {} });
    let name = json!({ "display_name": { "from": "Ana", "to": "Aninha" } });
    assert_eq!(
        changes,
        [
            ("account.profile_changed", &avatar),
            ("account.profile_changed", &avatar),
            ("account.profile_changed", &name),
        ]
    );
}

#[tokio::test]
async fn scheduling_cancelling_and_running_the_deletion() {
    let (db, _lease) = crate::db::test_db().await;
    let state = state(db.clone());
    let app = app_from(state.clone());
    let rapha = signup(&app, &db, "Rapha").await;
    let address = email_of("Rapha");
    let body = json!({ "display_name": "Rafa" });
    send(&app, Method::PATCH, "/me", Some(&rapha.cookie), body).await;
    let body = json!({ "current_password": PASSWORD });
    let (status, body, _) = send(
        &app,
        Method::POST,
        "/me/deletion",
        Some(&rapha.cookie),
        body,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // Entrar de novo cancela, no mesmo registro da entrada.
    let (status, signed, cookie) = login(&app, &address, PASSWORD).await;
    assert_eq!(
        (status, &signed["deletion_cancelled"]),
        (StatusCode::OK, &json!(true))
    );
    let rapha = User {
        id: rapha.id,
        cookie: cookie.unwrap(),
    };
    let items = activity(&app, &rapha).await;
    let scheduled = &items[2];
    assert!(
        scheduled["details"]["scheduled_for"].is_string(),
        "{scheduled}"
    );
    assert_eq!(
        summary(&items[..2]),
        [
            ev("deletion_cancelled", json!({})),
            ev("signed_in", json!({ "method": "password" })),
        ]
    );
    assert_eq!(scheduled["action"], "account.deletion_scheduled");

    let body = json!({ "current_password": PASSWORD });
    let (status, _, _) = send(
        &app,
        Method::POST,
        "/me/deletion",
        Some(&rapha.cookie),
        body,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let tick = api::realtime::tick(&state, Utc::now() + Duration::days(8))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(tick.deleted_accounts, 1);

    // Do agendador, sem pessoa nem IP; os de antes perdem os valores (o nome
    // de antes), mas ficam com o IP e o navegador (o rastro).
    let root = superadmin(&db, "Root").await;
    let (_, page) = get(&app, &format!("/admin/audit?person={}", rapha.id), &root).await;
    let items = page["items"].as_array().unwrap();
    let deleted = &items[0];
    assert_eq!(
        (
            &deleted["action"],
            &deleted["origin"],
            &deleted["actor"],
            &deleted["ip"]
        ),
        (
            &json!("account.deleted"),
            &json!("system"),
            &Value::Null,
            &Value::Null
        )
    );
    for item in &items[1..] {
        let ip = item["ip"].as_str().unwrap_or_else(|| panic!("{item}"));
        assert!(ip.starts_with(NETWORK), "{item}");
        assert_eq!(item["user_agent"], AGENT, "{item}");
    }
    let renamed = items
        .iter()
        .find(|i| i["action"] == "account.profile_changed")
        .unwrap();
    assert_eq!(renamed["changes"], json!({ "display_name": {} }));
}

/// Insere à mão um evento de comunidade sobre `target` (a frente que grava o
/// apelido fica em outra branch), com `changes`.
async fn member_event(db: &PgPool, action: &str, actor: i64, target: i64, changes: Value) {
    sqlx::query(
        "insert into audit_events
             (action, origin, actor_id, tenant_id, tenant_label, target_type, target_id, changes)
         values ($1, 'user', $2, 999, 'Quake BR', 'user', $3, $4)",
    )
    .bind(action)
    .bind(actor)
    .bind(target)
    .bind(changes)
    .execute(db)
    .await
    .unwrap();
}

/// Os `changes` dos eventos sobre `target`, por ação, na ordem.
async fn changes_about(db: &PgPool, target: i64) -> Vec<(String, Value)> {
    sqlx::query_as(
        "select action, changes from audit_events
         where target_type = 'user' and target_id = $1 order by id",
    )
    .bind(target)
    .fetch_all(db)
    .await
    .unwrap()
}

#[tokio::test]
async fn the_deleted_account_loses_its_nicknames_in_the_record() {
    let (db, _lease) = crate::db::test_db().await;
    let state = state(db.clone());
    let app = app_from(state.clone());
    let rapha = user(&db, "Rapha").await;
    let ana = user(&db, "Ana").await;
    let nickname = |from: &str, to: &str| json!({ "nickname": { "from": from, "to": to } });
    let role = json!({ "role": { "from": "player", "to": "organizer" } });
    member_event(
        &db,
        "member.nickname_changed",
        rapha.id,
        rapha.id,
        nickname("Rapha", "Raphinha"),
    )
    .await;
    member_event(
        &db,
        "member.nickname_changed",
        ana.id,
        rapha.id,
        nickname("Raphinha", "R"),
    )
    .await;
    member_event(&db, "member.role_changed", ana.id, rapha.id, role.clone()).await;
    // O de outra pessoa fica.
    member_event(
        &db,
        "member.nickname_changed",
        ana.id,
        ana.id,
        nickname("Ana", "Aninha"),
    )
    .await;

    let (status, body, _) = send(
        &app,
        Method::POST,
        "/me/deletion",
        Some(&rapha.cookie),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let tick = api::realtime::tick(&state, Utc::now() + Duration::days(8))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(tick.deleted_accounts, 1);

    let forgotten = json!({ "nickname": {} });
    let about: Vec<_> = changes_about(&db, rapha.id)
        .await
        .into_iter()
        .filter(|(action, _)| action.starts_with("member."))
        .collect();
    assert_eq!(
        about,
        [
            ("member.nickname_changed".to_owned(), forgotten.clone()),
            ("member.nickname_changed".to_owned(), forgotten),
            ("member.role_changed".to_owned(), role),
        ]
    );
    assert_eq!(
        changes_about(&db, ana.id).await,
        [(
            "member.nickname_changed".to_owned(),
            nickname("Ana", "Aninha")
        )]
    );
}
