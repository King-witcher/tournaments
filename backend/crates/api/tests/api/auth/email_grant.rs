//! O email posto pela administração: o link vai ao endereço, e só ele aberto
//! grava o email e entra na conta (`auth/email_grant.rs`).

use api::mail::Email;
use axum::{
    Router,
    http::{Method, StatusCode},
};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{add_discord, send_json, session_count, set_email, signup, skip_cooldown};
use crate::common::{User, app, err, link_token, mailbox, post, user};
use crate::feedback::superadmin;

const ADDRESS: &str = "novo@example.com";
const PASSWORD: &str = "senha forte 1";

async fn grant(app: &Router, admin: &User, user_id: i64, email: &str) -> (StatusCode, Value) {
    let uri = format!("/admin/accounts/{user_id}/email");
    post(app, &uri, admin, json!({ "email": email })).await
}

/// Manda o link e devolve o email que saiu.
async fn granted(app: &Router, db: &PgPool, admin: &User, user_id: i64) -> Email {
    skip_cooldown(db, ADDRESS).await;
    let (status, body) = grant(app, admin, user_id, " Novo@Example.com ").await;
    assert_eq!(
        (status, body),
        (StatusCode::ACCEPTED, json!({ "email": ADDRESS }))
    );
    mailbox(db).next().await
}

async fn confirm(
    app: &Router,
    email: &Email,
    password: Option<&str>,
) -> (StatusCode, Value, Option<String>) {
    let body = json!({ "token": link_token(email), "password": password });
    send_json(app, Method::POST, "/auth/email/grant/confirm", None, body).await
}

async fn email_of_account(db: &PgPool, user_id: i64) -> Option<String> {
    sqlx::query_scalar!("select email from users where id = $1", user_id)
        .fetch_one(db)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_link_puts_the_email_and_enters() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let root = superadmin(&db, "Root").await;
    let ana = user(&db, "Ana").await;
    add_discord(&db, ana.id).await;

    // Só para superadmin, como toda a área.
    let (status, _) = grant(&app, &ana, ana.id, ADDRESS).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let email = granted(&app, &db, &root, ana.id).await;
    assert_eq!(email.to, ADDRESS);
    assert!(email.text.contains("/pt/email/grant#"), "{}", email.text);
    assert!(email.text.contains("conta Ana"), "{}", email.text);
    assert_eq!(email_of_account(&db, ana.id).await, None, "só com o clique");

    // Com a senha nova: a conta passa a entrar também com email e senha, e as
    // outras sessões saem.
    let (status, body, session) = confirm(&app, &email, Some(PASSWORD)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["id"], ana.id);
    let session = session.expect("sessão no cookie");
    assert_eq!(
        email_of_account(&db, ana.id).await.as_deref(),
        Some(ADDRESS)
    );
    let me = User {
        id: ana.id,
        cookie: session,
    };
    assert_eq!(session_count(&app, &me).await, 1);
    let notice = mailbox(&db).next().await;
    assert_eq!(
        notice.to, ADDRESS,
        "aviso da senha nova; não havia email antes"
    );
    mailbox(&db).assert_empty().await;
    let login = json!({ "email": ADDRESS, "password": PASSWORD });
    let (status, _, _) = send_json(&app, Method::POST, "/auth/login", None, login).await;
    assert_eq!(status, StatusCode::OK);

    // Uso único.
    let (status, body, _) = confirm(&app, &email, None).await;
    assert_eq!((status, body), (StatusCode::GONE, err("auth.link_expired")));
}

#[tokio::test]
async fn replacing_the_email_warns_the_old_address() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let root = superadmin(&db, "Root").await;
    let rapha = signup(&app, &db, "Rapha", PASSWORD).await;

    let email = granted(&app, &db, &root, rapha.id).await;
    let (status, body, _) = confirm(&app, &email, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        email_of_account(&db, rapha.id).await.as_deref(),
        Some(ADDRESS)
    );
    // Sem senha nova, as sessões ficam.
    assert_eq!(session_count(&app, &rapha).await, 2);

    let notice = mailbox(&db).next().await;
    assert_eq!(notice.to, "rapha@example.com");
    assert!(
        notice
            .text
            .contains("A administração do site trocou o email"),
        "{}",
        notice.text
    );
    assert!(notice.text.contains(ADDRESS), "{}", notice.text);
    // A senha continua, agora com o email novo.
    let login = json!({ "email": ADDRESS, "password": PASSWORD });
    let (status, _, _) = send_json(&app, Method::POST, "/auth/login", None, login).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn a_change_made_meanwhile_wins() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let root = superadmin(&db, "Root").await;
    let ana = user(&db, "Ana").await;
    add_discord(&db, ana.id).await;

    let first = granted(&app, &db, &root, ana.id).await;
    // Um link novo derruba o anterior.
    let second = granted(&app, &db, &root, ana.id).await;
    let (status, _, _) = confirm(&app, &first, None).await;
    assert_eq!(status, StatusCode::GONE);

    // A pessoa pôs outro email antes de abrir o link.
    set_email(&db, ana.id, "ana@example.com").await;
    let (status, body, session) = confirm(&app, &second, None).await;
    assert_eq!(
        (status, body, session),
        (StatusCode::GONE, err("auth.link_expired"), None)
    );
    assert_eq!(
        email_of_account(&db, ana.id).await.as_deref(),
        Some("ana@example.com")
    );
}

#[tokio::test]
async fn refusals() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let root = superadmin(&db, "Root").await;
    let ana = user(&db, "Ana").await;
    set_email(&db, ana.id, "ana@example.com").await;
    let bia = user(&db, "Bia").await;
    add_discord(&db, bia.id).await;

    let cases = [
        (
            ana.id,
            "ana@example.com",
            StatusCode::CONFLICT,
            "auth.email_unchanged",
        ),
        (
            bia.id,
            "ana@example.com",
            StatusCode::CONFLICT,
            "auth.email_taken",
        ),
        (
            bia.id,
            "sem arroba",
            StatusCode::UNPROCESSABLE_ENTITY,
            "email.invalid",
        ),
        (0, ADDRESS, StatusCode::NOT_FOUND, "admin.account_not_found"),
    ];
    for (user_id, email, status, code) in cases {
        assert_eq!(
            grant(&app, &root, user_id, email).await,
            (status, err(code)),
            "{email}"
        );
    }
    let gone = user(&db, "Cid").await;
    sqlx::query!(
        "update users set display_name = '', deleted_at = now() where id = $1",
        gone.id
    )
    .execute(&db)
    .await
    .unwrap();
    assert_eq!(
        grant(&app, &root, gone.id, ADDRESS).await,
        (StatusCode::CONFLICT, err("admin.account_deleted"))
    );
    mailbox(&db).assert_empty().await;
}
