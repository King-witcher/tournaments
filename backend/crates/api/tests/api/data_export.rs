//! A cópia dos dados (`GET /me/export`): o arquivo com o que a conta jogou,
//! sem a senha nem nada de outra conta, o registro do pedido, o limite por
//! hora e o login exigido.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::common::*;
use crate::matches::{copa, play, players, single, start};

/// O pedido de `who`: o status, o `Content-Disposition` e o corpo em texto.
async fn export(app: &Router, who: Option<&User>) -> (StatusCode, Option<String>, String) {
    let mut req = Request::get("/me/export");
    if let Some(u) = who {
        req = req.header(header::COOKIE, &u.cookie);
    }
    let res = app
        .clone()
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let disposition = res
        .headers()
        .get(header::CONTENT_DISPOSITION)
        .map(|v| v.to_str().unwrap().to_owned());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        disposition,
        String::from_utf8(bytes.to_vec()).unwrap(),
    )
}

/// Senha e email gravados direto, como o cadastro deixaria.
async fn with_password(db: &PgPool, who: &User, email: &str) {
    sqlx::query!("update users set email = $2 where id = $1", who.id, email)
        .execute(db)
        .await
        .unwrap();
    sqlx::query!(
        "insert into password_credentials (user_id, password_hash) values ($1, '$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$aGFzaA')",
        who.id
    )
    .execute(db)
    .await
    .unwrap();
}

#[tokio::test]
async fn the_file_has_what_the_account_played_and_nothing_of_others() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 2).await;
    start(&app, &ana, copa(single(1, 1)), &[&p[0], &p[1]]).await;
    play(&app, &p[0], &p[1], "wb-1-1", 1, 0).await;
    with_password(&db, &p[0], "p1@exemplo.com").await;
    with_password(&db, &p[1], "p2@exemplo.com").await;
    sqlx::query!(
        "insert into push_subscriptions (user_id, endpoint, p256dh, auth, locale)
         values ($1, 'https://push.exemplo.com/de-p2', repeat('a', 87), repeat('b', 22), 'pt')",
        p[1].id
    )
    .execute(&db)
    .await
    .unwrap();

    let (status, disposition, text) = export(&app, Some(&p[0])).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    let disposition = disposition.unwrap();
    assert!(
        disposition.starts_with("attachment; filename=\"telefrag-dados-")
            && disposition.ends_with(".json\""),
        "{disposition}"
    );
    // Indentado, para ler num editor; sem o hash nem nada da outra conta.
    assert!(text.starts_with("{\n  \"about\""), "{text}");
    for absent in ["argon2", "p2@exemplo.com", "de-p2"] {
        assert!(!text.contains(absent), "{absent}");
    }

    let file: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(file["account"]["display_name"], "P1");
    assert_eq!(file["account"]["email"], "p1@exemplo.com");
    assert!(file["sign_in"]["password_set_at"].is_string());
    assert_eq!(file["sessions"].as_array().unwrap().len(), 1);
    assert_eq!(file["sessions"][0]["current"], true);
    assert_eq!(file["communities"][0]["name"], "Tenant quake-br");
    assert_eq!(file["communities"][0]["nickname"], "P1");
    assert_eq!(file["communities"][0]["url"], format!("{WEB}/quake-br"));
    assert_eq!(file["tournaments"][0]["tournament"], "Copa de Outubro");
    assert_eq!(
        file["tournaments"][0]["url"],
        format!("{WEB}/quake-br/copa")
    );
    assert_eq!(file["matches"][0]["match"], "wb-1-1");
    assert_eq!(file["matches"][0]["opponent"], "P2");
    assert_eq!(file["matches"][0]["won"], true);
    let games = file["games"].as_array().unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0]["your_frags"], 10);
    assert_eq!(games[0]["reported_by_you"], true);
    assert_eq!(file["push_subscriptions"], Value::Array(vec![]));
    assert!(file["private_links_valid_until"].is_null());

    // O próprio pedido vai ao registro e sai no arquivo, com o navegador e o IP
    // (aqui, sem nenhum dos dois).
    let actions: Vec<_> = file["account_activity"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["action"].as_str().unwrap())
        .collect();
    assert_eq!(actions, ["account.data_exported"]);
    let (_, activity) = get(&app, "/me/activity", &p[0]).await;
    assert_eq!(activity["items"][0]["action"], "account.data_exported");
}

#[tokio::test]
async fn five_per_hour() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let ana = user(&db, "Ana").await;
    for _ in 0..5 {
        let (status, _, text) = export(&app, Some(&ana)).await;
        assert_eq!(status, StatusCode::OK, "{text}");
    }
    let (status, _, text) = export(&app, Some(&ana)).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    let body: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(body["error"], "data_export.rate_limited");
    assert_eq!(body["params"]["minutes"], 60);

    // O limite é por conta.
    let bia = user(&db, "Bia").await;
    let (status, _, _) = export(&app, Some(&bia)).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn needs_a_session() {
    let (db, _lease) = crate::db::test_db().await;
    let (status, _, text) = export(&app(db), None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        serde_json::from_str::<Value>(&text).unwrap(),
        err("auth.unauthenticated")
    );
}

/// As imagens do bucket privado saem com link assinado, e o topo diz até
/// quando ele vale (de 1 a 2 horas: a assinatura começa na hora cheia).
#[tokio::test]
async fn private_images_go_as_signed_links() {
    let (db, _lease) = crate::db::test_db().await;
    let cup = crate::screenshots::cup(&db, 1, serde_json::json!({})).await;
    let key = "screenshots/quake-br/copa/wb-1-1/mapa-1-AAAAAAAAAAAAAAAAAAAAAA.webp";
    sqlx::query!(
        "insert into match_screenshots
             (tenant_id, tournament_id, stage, match_key, number, object_key, content_type,
              size, uploaded_by, attached_at, upload_expires_at)
         select t.tenant_id, t.id, 1, 'wb-1-1', 1, $2, 'image/webp', 100, $1, now(),
                now() + interval '10 minutes'
         from tournaments t where t.slug = 'copa'",
        cup.p1.id,
        key
    )
    .execute(&db)
    .await
    .unwrap();

    let (status, _, text) = export(&cup.app, Some(&cup.p1)).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    let file: Value = serde_json::from_str(&text).unwrap();
    let url = file["screenshots"][0]["url"].as_str().unwrap();
    assert!(
        url.contains(key) && url.contains("X-Amz-Signature"),
        "{url}"
    );
    let at = |field: &str| {
        file[field]
            .as_str()
            .unwrap()
            .parse::<chrono::DateTime<chrono::Utc>>()
            .unwrap()
    };
    let valid = at("private_links_valid_until") - at("generated_at");
    assert!(
        valid > chrono::TimeDelta::hours(1) && valid <= chrono::TimeDelta::hours(2),
        "{valid}"
    );

    // Quem não enviou não leva a captura.
    let (_, _, text) = export(&cup.app, Some(&cup.p2)).await;
    let file: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(file["screenshots"], Value::Array(vec![]));
    assert!(file["private_links_valid_until"].is_null());
}

/// Quem enviou cada arquivo, de onde (o rastro que fica depois da exclusão):
/// os da pessoa, com IP, navegador e a saída; os de outra conta, não.
#[tokio::test]
async fn the_file_has_who_sent_each_upload_and_from_where() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    sqlx::query(
        "insert into upload_records
             (user_id, kind, object_key, content_type, size, ip, user_agent, tenant_id,
              tenant_slug, created_at, released_at)
         values ($1, 'logo', 'logos/quake-br/a.jpg', 'image/jpeg', 1000, '203.0.113.9',
                 'Navegador/2', 1, 'quake-br', now() - interval '2 days', now() - interval '1 day'),
                ($2, 'avatar', 'avatars/b.jpg', 'image/jpeg', 900, '198.51.100.1', null, null,
                 null, now(), null)",
    )
    .bind(ana.id)
    .bind(bia.id)
    .execute(&db)
    .await
    .unwrap();
    let (status, _, body) = export(&app, Some(&ana)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let file: Value = serde_json::from_str(&body).unwrap();
    let uploads = file["uploads"].as_array().unwrap();
    assert_eq!(uploads.len(), 1, "{uploads:?}");
    let logo = &uploads[0];
    assert_eq!(
        (
            &logo["kind"],
            &logo["file"],
            &logo["size"],
            &logo["content_type"],
            &logo["community"],
            &logo["tournament"],
            &logo["ip"],
            &logo["browser"],
        ),
        (
            &json!("logo"),
            &json!("logos/quake-br/a.jpg"),
            &json!(1000),
            &json!("image/jpeg"),
            &json!("quake-br"),
            &Value::Null,
            &json!("203.0.113.9"),
            &json!("Navegador/2"),
        )
    );
    assert!(
        logo["at"].is_string() && logo["released_at"].is_string(),
        "{logo}"
    );
    assert!(!body.contains("198.51.100.1"));
}
