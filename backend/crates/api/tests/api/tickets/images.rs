//! As imagens: pedir a URL, mandar ao bucket e enviar os ids com a mensagem,
//! que confere cada uma no bucket; o que não é de quem escreve, não chegou ou
//! chegou diferente é recusado. Excluir o torneio leva as imagens para a fila
//! de exclusão, e a rotina diária apaga do bucket e tira os uploads nunca
//! usados.

use api::tickets;
use axum::http::{Method, StatusCode};
use chrono::{Duration, Utc};
use serde_json::json;
use sqlx::PgPool;

use super::*;
use crate::matches::COPA;
use crate::screenshots::put_to_bucket;

async fn stored(db: &PgPool) -> Vec<String> {
    sqlx::query_scalar("select object_key from ticket_images order by id")
        .fetch_all(db)
        .await
        .unwrap()
}

async fn queued(db: &PgPool) -> Vec<String> {
    sqlx::query_scalar("select object_key from ticket_image_deletions order by object_key")
        .fetch_all(db)
        .await
        .unwrap()
}

#[tokio::test]
async fn images_go_with_the_ticket_and_the_replies() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    let (status, settings) = call(&d.app, Method::GET, "/tickets/settings", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        (&settings["images"], &settings["max_images"]),
        (&json!(true), &json!(4))
    );

    let (first, second) = (uploaded(&d.app, &d.p1).await, uploaded(&d.app, &d.p1).await);
    let body = json!({ "title": "Placar", "body": "Duas capturas.", "images": [second, first] });
    assert_eq!(open_with(&d.app, &d.p1, body).await.0, StatusCode::CREATED);
    let reply_image = uploaded(&d.app, &d.ana).await;
    let (status, body) = reply(
        &d.app,
        &d.ana,
        1,
        json!({ "body": "Vi.", "images": [reply_image] }),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    let t = ticket(&d.app, &d.p1, 1).await;
    let ids = |m: &serde_json::Value| -> Vec<i64> {
        m["images"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["id"].as_i64().unwrap())
            .collect()
    };
    // Na ordem em que foram pedidas.
    assert_eq!(ids(&t["messages"][0]), [first, second]);
    assert_eq!(ids(&t["messages"][1]), [reply_image]);
    let url = t["messages"][0]["images"][0]["url"].as_str().unwrap();
    assert!(url.contains("/tickets/quake-br/copa/"), "{url}");
    assert_eq!(d.s3.keys().len(), 3);

    // O upload já usado não vai de novo.
    let (status, body) = reply(
        &d.app,
        &d.p1,
        1,
        json!({ "body": "De novo", "images": [first] }),
    )
    .await;
    assert_eq!(
        (status, body),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            err("ticket.image_not_found")
        )
    );
}

#[tokio::test]
async fn uploads_are_checked_before_they_go() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    let n = open(&d.app, &d.p1, "Capturas").await;
    let not_found = (
        StatusCode::UNPROCESSABLE_ENTITY,
        err("ticket.image_not_found"),
    );
    // De outra pessoa, repetido.
    let bia = uploaded(&d.app, &d.bia).await;
    assert_eq!(
        reply(&d.app, &d.p1, n, json!({ "body": "x", "images": [bia] })).await,
        not_found
    );
    let mine = uploaded(&d.app, &d.p1).await;
    assert_eq!(
        reply(
            &d.app,
            &d.p1,
            n,
            json!({ "body": "x", "images": [mine, mine] })
        )
        .await,
        not_found
    );

    // Não chegou ao bucket.
    let (_, missing) = request_upload(&d.app, &d.p1, 1000).await;
    let (status, body) = reply(
        &d.app,
        &d.p1,
        n,
        json!({ "body": "x", "images": [missing["id"]] }),
    )
    .await;
    assert_eq!(
        (status, body),
        (StatusCode::CONFLICT, err("ticket.upload_missing"))
    );

    // Chegou com outro tamanho: é descartado.
    let (_, wrong) = request_upload(&d.app, &d.p1, 1000).await;
    d.s3.put(
        &object_of(&db, wrong["id"].as_i64().unwrap()).await,
        "image/webp",
        vec![1; 10],
    );
    let (status, body) = reply(
        &d.app,
        &d.p1,
        n,
        json!({ "body": "x", "images": [wrong["id"]] }),
    )
    .await;
    assert_eq!(
        (status, body),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            err("ticket.upload_invalid")
        )
    );
    let (status, body) = reply(
        &d.app,
        &d.p1,
        n,
        json!({ "body": "x", "images": [wrong["id"]] }),
    )
    .await;
    assert_eq!((status, body), not_found);
    assert_eq!(
        ticket(&d.app, &d.p1, n).await["messages"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

async fn object_of(db: &PgPool, id: i64) -> String {
    sqlx::query_scalar("select object_key from ticket_images where id = $1")
        .bind(id)
        .fetch_one(db)
        .await
        .unwrap()
}

#[tokio::test]
async fn without_the_bucket_tickets_go_without_images() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    create_tournament(&app, &ana, duel("copa")).await;
    publish(&app, &ana, "copa").await;
    let (_, settings) = call(&app, Method::GET, "/tickets/settings", None, None).await;
    assert_eq!(settings["images"], false);
    let off = (
        StatusCode::SERVICE_UNAVAILABLE,
        err("ticket.images_not_configured"),
    );
    assert_eq!(request_upload(&app, &bia, 1000).await, off);
    let body = json!({ "title": "x", "body": "y", "images": [1] });
    assert_eq!(open_with(&app, &bia, body).await, off);
    assert_eq!(open(&app, &bia, "Sem imagem").await, 1);
}

#[tokio::test]
async fn deleting_the_tournament_queues_its_images_and_the_daily_routine_clears_them() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    let used = uploaded(&d.app, &d.p1).await;
    let body = json!({ "title": "Placar", "body": "x", "images": [used] });
    assert_eq!(open_with(&d.app, &d.p1, body).await.0, StatusCode::CREATED);
    let (_, abandoned) = request_upload(&d.app, &d.p1, 10).await;
    assert_eq!(
        put_to_bucket(&abandoned, "image/webp", vec![1; 10]).await,
        StatusCode::OK
    );
    let storage = d.state.storage.as_ref().unwrap();

    // O upload nunca usado sai em um dia.
    let later = tickets::sweep(&db, storage, Utc::now() + Duration::hours(25))
        .await
        .unwrap();
    assert_eq!(
        (later.abandoned, later.deleted, later.drained),
        (1, 1, true)
    );
    assert_eq!(stored(&db).await.len(), 1);
    assert_eq!(d.s3.keys().len(), 1);

    let confirm = Some(json!({ "confirm_slug": "copa" }));
    let (status, body) = call(&d.app, Method::DELETE, COPA, Some(&d.ana), confirm).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    assert_eq!(stored(&db).await, Vec::<String>::new());
    let queue = queued(&db).await;
    assert_eq!(queue.len(), 1);
    let count: i64 = sqlx::query_scalar("select count(*) from tickets")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(count, 0);

    // Na passada seguinte (a URL de upload já venceu), sai do bucket.
    let done = tickets::sweep(&db, storage, Utc::now() + Duration::days(2))
        .await
        .unwrap();
    assert_eq!((done.deleted, done.drained), (1, true));
    assert!(d.s3.keys().is_empty());
    assert_eq!(queued(&db).await, Vec::<String>::new());
}
