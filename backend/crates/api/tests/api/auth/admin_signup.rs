//! A conta criada pela administração: email e senha, sem mandar nada ao email,
//! que pode ser inventado (`auth/admin_signup.rs`).

use axum::{
    Router,
    http::{Method, StatusCode},
};
use serde_json::{Value, json};

use super::send_json;
use crate::common::{User, err, mailbox, post, user};
use crate::feedback::superadmin;

const PASSWORD: &str = "senha forte 1";

async fn create(app: &Router, admin: &User, email: &str, password: &str) -> (StatusCode, Value) {
    let body = json!({ "display_name": " Rapha ", "email": email, "password": password });
    post(app, "/admin/accounts", admin, body).await
}

#[tokio::test]
async fn the_account_is_born_confirmed_without_any_email() {
    let (db, _lease) = crate::db::test_db().await;
    let app = crate::common::app(db.clone());
    let root = superadmin(&db, "Root").await;
    let ana = user(&db, "Ana").await;

    // Só para superadmin, como toda a área.
    let (status, _) = create(&app, &ana, "rapha@telefrag.invalid", PASSWORD).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, body) = create(&app, &root, " Rapha@Telefrag.INVALID ", PASSWORD).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["email"], "rapha@telefrag.invalid");
    let user_id = body["user_id"].as_i64().unwrap();
    let row = sqlx::query!(
        "select display_name, locale, terms_accepted_at is null as \"no_terms!\" from users where id = $1",
        user_id
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(
        (row.display_name.as_str(), row.locale.as_str()),
        ("Rapha", "pt")
    );
    assert!(row.no_terms, "quem aceitou os termos não foi a pessoa");
    let event = sqlx::query!(
        "select actor_id, details->>'method' as method, ip is null as \"no_ip!\"
         from audit_events where action = 'account.created' and target_id = $1",
        user_id
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(
        (event.actor_id, event.method.as_deref(), event.no_ip),
        (Some(root.id), Some("admin"), true)
    );

    // Entra com a senha, e quem criou não ganhou sessão nela.
    let login = json!({ "email": "rapha@telefrag.invalid", "password": PASSWORD });
    let (status, body, _) = send_json(&app, Method::POST, "/auth/login", None, login).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["id"], user_id);

    // O domínio reservado não recebe: entrar por email responde igual, sem envio.
    let ask = json!({ "email": "rapha@telefrag.invalid" });
    let (status, _, _) = send_json(&app, Method::POST, "/auth/email/login", None, ask).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    mailbox(&db).assert_empty().await;
}

#[tokio::test]
async fn refusals() {
    let (db, _lease) = crate::db::test_db().await;
    let app = crate::common::app(db.clone());
    let root = superadmin(&db, "Root").await;
    let (status, _) = create(&app, &root, "rapha@telefrag.invalid", PASSWORD).await;
    assert_eq!(status, StatusCode::CREATED);

    for (email, password, status, code) in [
        (
            "rapha@telefrag.invalid",
            PASSWORD,
            StatusCode::CONFLICT,
            "auth.email_taken",
        ),
        (
            "outra@telefrag.invalid",
            "curta",
            StatusCode::UNPROCESSABLE_ENTITY,
            "auth.password_invalid",
        ),
        (
            "rapha",
            PASSWORD,
            StatusCode::UNPROCESSABLE_ENTITY,
            "email.invalid",
        ),
    ] {
        assert_eq!(
            create(&app, &root, email, password).await,
            (status, err(code)),
            "{email}"
        );
    }
    // Descartável passa: nada é mandado a ele.
    let (status, body) = create(&app, &root, "x@mailinator.com", PASSWORD).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
}
