//! O rastro que sobrevive à exclusão de conta: quem enviou cada upload
//! registrado, de onde, a saída do arquivo marcada pelo banco, e a retenção
//! de um ano que respeita a retenção legal. O registro selado da conta fica
//! em `auth::deletion`; as regras do banco, em `schema::trace`.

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

use crate::common::*;
use crate::{images, screenshots};

const IP: &str = "203.0.113.9";
const AGENT: &str = "Navegador/2";

/// `POST` vazio de `who`, com o IP (o cabeçalho do Cloudflare) e o navegador.
async fn post_from(app: &Router, uri: &str, who: &User) -> (StatusCode, Value) {
    send_from(app, uri, who, None).await
}

/// `POST` de `who` com o corpo, o IP e o navegador.
async fn send_from(
    app: &Router,
    uri: &str,
    who: &User,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(header::COOKIE, &who.cookie)
        .header(header::USER_AGENT, AGENT)
        .header("cf-connecting-ip", IP);
    let req = match body {
        Some(json) => req
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// O registro do objeto: (quem, tipo, IP, navegador, tamanho, comunidade,
/// torneio, saiu).
#[derive(Debug, PartialEq, sqlx::FromRow)]
struct Record {
    user_id: i64,
    kind: String,
    ip: Option<String>,
    user_agent: Option<String>,
    size: i32,
    tenant_slug: Option<String>,
    tournament_slug: Option<String>,
    released: bool,
}

async fn record(db: &PgPool, key: &str) -> Record {
    sqlx::query_as(
        "select user_id, kind, host(ip) as ip, user_agent, size, tenant_slug, tournament_slug,
                released_at is not null as released
         from upload_records where object_key = $1",
    )
    .bind(key)
    .fetch_one(db)
    .await
    .unwrap()
}

async fn records(db: &PgPool) -> i64 {
    sqlx::query_scalar!(r#"select count(*) as "n!" from upload_records"#)
        .fetch_one(db)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_photo_leaves_who_sent_it_until_a_year_after_it_goes() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, _state, _s3, ana) = images::app_with_bucket(&db).await;
    let (app, ana, db) = (&app, &ana, &db);
    let send = |before: i64| async move {
        let (status, upload) = images::request(app, ana, "/me/avatar", 1000).await;
        assert_eq!(status, StatusCode::CREATED, "{upload}");
        assert_eq!(
            images::put_to_bucket(&upload, vec![7; 1000]).await,
            StatusCode::OK
        );
        // Pedido e não registrado, nada no rastro.
        assert_eq!(records(db).await, before);
        let uri = format!("/me/avatar/uploads/{}/attach", upload["id"]);
        let (status, image) = post_from(app, &uri, ana).await;
        assert_eq!(status, StatusCode::OK, "{image}");
        images::key(image["url"].as_str().unwrap())
    };
    let first = send(0).await;
    let sent = Record {
        user_id: ana.id,
        kind: "avatar".into(),
        ip: Some(IP.into()),
        user_agent: Some(AGENT.into()),
        size: 1000,
        tenant_slug: None,
        tournament_slug: None,
        released: false,
    };
    assert_eq!(record(db, &first).await, sent);
    // Trocada, a de antes entra na fila do bucket e o registro marca a saída.
    let second = send(1).await;
    assert_eq!(
        record(db, &first).await,
        Record {
            released: true,
            ..sent
        }
    );
    assert!(!record(db, &second).await.released);
}

#[tokio::test]
async fn the_screenshot_leaves_who_sent_it_and_where() {
    let (db, _lease) = crate::db::test_db().await;
    let cup = screenshots::cup(&db, 3, json!({})).await;
    let uri = screenshots::screenshots_uri(screenshots::FINAL, 1);
    let (status, upload) =
        screenshots::request_upload(&cup.app, &cup.p1, screenshots::FINAL, 1, "image/webp", 1000)
            .await;
    assert_eq!(status, StatusCode::CREATED, "{upload}");
    let sent = screenshots::put_to_bucket(&upload, "image/webp", vec![7; 1000]).await;
    assert_eq!(sent, StatusCode::OK);
    let (status, body) =
        post_from(&cup.app, &format!("{uri}/{}/attach", upload["id"]), &cup.p1).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let key = screenshots::object_key(&db, &upload["id"]).await;
    let attached = Record {
        user_id: cup.p1.id,
        kind: "screenshot".into(),
        ip: Some(IP.into()),
        user_agent: Some(AGENT.into()),
        size: 1000,
        tenant_slug: Some("quake-br".into()),
        tournament_slug: Some("copa".into()),
        released: false,
    };
    assert_eq!(record(&db, &key).await, attached);
    // Removido, o arquivo sai, e o registro fica com a saída.
    let (status, body) = delete(&cup.app, &format!("{uri}/{}", upload["id"]), &cup.p1).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    assert_eq!(
        record(&db, &key).await,
        Record {
            released: true,
            ..attached
        }
    );
}

#[tokio::test]
async fn the_community_logo_leaves_who_sent_it() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, _state, _s3, ana) = images::app_with_bucket(&db).await;
    let base = "/tenants/quake-br/logo";
    let (status, upload) = images::request(&app, &ana, base, 1000).await;
    assert_eq!(status, StatusCode::CREATED, "{upload}");
    let sent = images::put_to_bucket(&upload, vec![7; 1000]).await;
    assert_eq!(sent, StatusCode::OK);
    let uri = format!("{base}/uploads/{}/attach", upload["id"]);
    let (status, image) = post_from(&app, &uri, &ana).await;
    assert_eq!(status, StatusCode::OK, "{image}");
    let key = images::key(image["url"].as_str().unwrap());
    assert_eq!(
        record(&db, &key).await,
        Record {
            user_id: ana.id,
            kind: "logo".into(),
            ip: Some(IP.into()),
            user_agent: Some(AGENT.into()),
            size: 1000,
            tenant_slug: Some("quake-br".into()),
            tournament_slug: None,
            released: false,
        }
    );
}

/// O anexo do chamado e o do feedback ficam no rastro quando vão com a
/// mensagem; o feedback, com a comunidade e o torneio da página.
#[tokio::test]
async fn ticket_and_feedback_images_leave_who_sent_them() {
    let (db, _lease) = crate::db::test_db().await;
    let desk = crate::tickets::desk(&db).await;
    let image = crate::tickets::uploaded(&desk.app, &desk.p1).await;
    let body = json!({ "title": "Lag", "body": "O servidor caiu.", "images": [image] });
    let (status, created) =
        send_from(&desk.app, crate::tickets::TICKETS, &desk.p1, Some(body)).await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let key: String = sqlx::query_scalar("select object_key from ticket_images where id = $1")
        .bind(image)
        .fetch_one(&db)
        .await
        .unwrap();
    let ticket = Record {
        user_id: desk.p1.id,
        kind: "ticket".into(),
        ip: Some(IP.into()),
        user_agent: Some(AGENT.into()),
        size: 1000,
        tenant_slug: Some("quake-br".into()),
        tournament_slug: Some("copa".into()),
        released: false,
    };
    assert_eq!(record(&db, &key).await, ticket);

    let image = crate::feedback::uploaded(&desk.app, &desk.p1).await;
    let body = crate::feedback::body(json!({ "path": "/pt/quake-br/copa", "images": [image] }));
    let (status, sent) = send_from(&desk.app, "/feedback", &desk.p1, Some(body)).await;
    assert_eq!(status, StatusCode::CREATED, "{sent}");
    let key: String = sqlx::query_scalar("select object_key from feedback_images where id = $1")
        .bind(image)
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(
        record(&db, &key).await,
        Record {
            kind: "feedback".into(),
            ..ticket
        }
    );
}

/// O rastro de `user`: um registro selado vencido há `days` dias e um upload
/// que saiu há `400` dias, além de um evento de conta de 400 dias.
async fn old_trace(db: &PgPool, user: i64, days: i32) {
    sqlx::query(
        "insert into deleted_accounts
             (user_id, email, display_name, identities, had_password, nicknames,
              account_created_at, deleted_at, keep_until)
         values ($1, null, 'X', '[]', false, '[]', now() - interval '3 years',
                 now() - interval '1 year' - make_interval(days => $2),
                 now() - make_interval(days => $2))",
    )
    .bind(user)
    .bind(days)
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "insert into upload_records
             (user_id, kind, object_key, content_type, size, created_at, released_at)
         values ($1, 'avatar', 'avatars/' || $1 || '.jpg', 'image/jpeg', 10,
                 now() - interval '500 days', now() - interval '400 days')",
    )
    .bind(user)
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "insert into audit_events (action, origin, target_type, target_id, ip, created_at)
         values ('account.signed_in', 'user', 'user', $1, '203.0.113.9', now() - interval '400 days')",
    )
    .bind(user)
    .execute(db)
    .await
    .unwrap();
}

#[tokio::test]
async fn the_sweep_drops_the_old_trace_but_not_under_a_legal_hold() {
    let (db, _lease) = crate::db::test_db().await;
    sqlx::query("delete from audit_events")
        .execute(&db)
        .await
        .unwrap();
    // 1 e 2 venceram; 3 ainda não. O 2 tem uma retenção legal até amanhã.
    old_trace(&db, 1, 1).await;
    old_trace(&db, 2, 1).await;
    old_trace(&db, 3, -1).await;
    // Ainda em uso (sem saída) e saída há menos de um ano.
    sqlx::query(
        "insert into upload_records (user_id, kind, object_key, content_type, size, created_at, released_at)
         values (1, 'avatar', 'avatars/em-uso.jpg', 'image/jpeg', 10, now() - interval '3 years', null),
                (1, 'avatar', 'avatars/recente.jpg', 'image/jpeg', 10, now() - interval '3 years',
                 now() - interval '300 days')",
    )
    .execute(&db)
    .await
    .unwrap();
    sqlx::query(
        "insert into legal_holds (user_id, held_until, reason)
         values (2, now() + interval '1 day', 'Ofício 123/2026')",
    )
    .execute(&db)
    .await
    .unwrap();

    let now = Utc::now();
    let swept = api::audit::sweep_due(&db, now).await.unwrap();
    let expected = api::audit::Sweep {
        deleted: 2,
        accounts: 1,
        uploads: 2,
    };
    assert_eq!(swept, Some(expected));
    let left: Vec<i64> =
        sqlx::query_scalar("select user_id from deleted_accounts order by user_id")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(left, [2, 3]);
    let uploads: Vec<String> = sqlx::query_scalar(
        r#"select object_key from upload_records order by object_key collate "C""#,
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(
        uploads,
        ["avatars/2.jpg", "avatars/em-uso.jpg", "avatars/recente.jpg"]
    );
    let events: Vec<i64> =
        sqlx::query_scalar("select target_id from audit_events order by target_id")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(events, [2]);

    // Vencida a retenção legal, sai na passada seguinte.
    let swept = api::audit::sweep_due(&db, now + Duration::days(2))
        .await
        .unwrap()
        .unwrap();
    assert_eq!((swept.deleted, swept.accounts, swept.uploads), (1, 2, 1));
}
