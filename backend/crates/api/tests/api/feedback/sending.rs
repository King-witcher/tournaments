//! Mandar feedback: o texto e o contexto, as imagens conferidas no bucket e
//! os limites.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use super::*;
use crate::common::*;
use crate::screenshots::app_with_bucket;

#[tokio::test]
async fn text_and_context_are_kept() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _bia) = quake_br(&db).await;
    create_tournament(&app, &ana, duel("copa")).await;
    let admin = superadmin(&db, "Root").await;

    let id = send(
        &app,
        &ana,
        json!({
            "title": "  Chave no celular ",
            "message": "  A chave não carrega.\r\n\r\nNo celular.  ",
            "path": "/es/quake-br/copa/bracket?stage=2",
            "locale": "es",
        }),
    )
    .await;
    let d = detail(&app, &admin, id).await;
    assert_eq!(d["title"], "Chave no celular");
    assert_eq!(d["message"], "A chave não carrega.\n\nNo celular.");
    assert_eq!(d["author"]["user_id"], ana.id);
    assert_eq!(d["author"]["member_of_tenant"], true);
    let c = &d["context"];
    assert_eq!(c["path"], "/quake-br/copa/bracket");
    assert_eq!(c["locale"], "es");
    assert_eq!(c["theme"], "dark");
    assert_eq!(
        (&c["viewport_width"], &c["viewport_height"]),
        (&json!(1440), &json!(900))
    );
    assert_eq!(
        c["tenant"],
        json!({ "slug": "quake-br", "name": "Tenant quake-br" })
    );
    assert_eq!(c["tournament"]["slug"], "copa");
    assert_eq!(d["images"], json!([]));

    // A sala de veto não deixa o token; página de fora das comunidades fica
    // sem comunidade.
    let id = send(&app, &ana, json!({ "path": "/pt/veto/AbCdEf123456" })).await;
    let mut d = detail(&app, &admin, id).await;
    let c = d["context"].take();
    assert_eq!(c["path"], "/veto/[token]");
    assert_eq!(c["tenant"], Value::Null);
}

#[tokio::test]
async fn what_is_refused() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let ana = user(&db, "Ana").await;

    let refused = |changes: Value| {
        let app = app.clone();
        let ana = &ana;
        async move { post(&app, "/feedback", ana, body(changes)).await }
    };
    // O título: obrigatório, numa linha, até 120.
    for title in [
        json!(" \n "),
        json!("a".repeat(121)),
        json!("Chave\nquebrada"),
    ] {
        let (status, e) = refused(json!({ "title": title })).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            e,
            json!({ "error": "feedback.title_invalid", "params": { "max": 120 } }),
            "{title}"
        );
    }
    let mut untitled = body(json!({}));
    untitled.as_object_mut().unwrap().remove("title");
    let (status, e) = post(&app, "/feedback", &ana, untitled).await;
    assert_eq!(
        (status, e),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            err("request.invalid_body")
        )
    );
    let (status, e) = refused(json!({ "message": "a".repeat(5001) })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        e,
        json!({ "error": "feedback.message_invalid", "params": { "max": 5000 } })
    );
    let (_, e) = refused(json!({ "images": [1, 2, 3, 4] })).await;
    assert_eq!(
        e,
        json!({ "error": "feedback.too_many_images", "params": { "max": 3 } })
    );
    let (_, e) = refused(json!({ "path": "me" })).await;
    assert_eq!(e, err("feedback.path_invalid"));
    // Sem o bucket, imagem nenhuma.
    let (status, e) = refused(json!({ "images": [1] })).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(e, err("feedback.not_configured"));
    let (status, e) = super::request_upload(&app, &ana, 10).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(e, err("feedback.not_configured"));

    let (status, settings) = call(&app, Method::GET, "/feedback/settings", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(settings["images_enabled"], false);
    assert_eq!(
        (&settings["max_title"], &settings["max_message"]),
        (&json!(120), &json!(5000))
    );

    let (status, e) = call(&app, Method::POST, "/feedback", None, Some(body(json!({})))).await;
    assert_eq!(
        (status, e),
        (StatusCode::UNAUTHORIZED, err("auth.unauthenticated"))
    );
}

#[tokio::test]
async fn the_message_is_optional() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let ana = user(&db, "Ana").await;
    let admin = superadmin(&db, "Root").await;

    // Sem a chave, nula ou só espaços: fica só o título (até 120 caracteres).
    let mut absent = body(json!({ "title": "é".repeat(120) }));
    absent.as_object_mut().unwrap().remove("message");
    let (status, sent) = post(&app, "/feedback", &ana, absent).await;
    assert_eq!(status, StatusCode::CREATED, "{sent}");
    let ids = [
        sent["id"].as_i64().unwrap(),
        send(&app, &ana, json!({ "message": null })).await,
        send(&app, &ana, json!({ "message": " \r\n\t " })).await,
    ];
    for id in ids {
        assert_eq!(detail(&app, &admin, id).await["message"], Value::Null);
    }
    let stored: i64 = sqlx::query_scalar("select count(*) from feedback where message is null")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(stored, 3);
    assert_eq!(detail(&app, &admin, ids[0]).await["title"], "é".repeat(120));
}

#[tokio::test]
async fn images_go_with_the_feedback_in_order() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, _state, s3) = app_with_bucket(&db).await;
    let ana = user(&db, "Ana").await;
    let admin = superadmin(&db, "Root").await;
    let first = uploaded(&app, &ana).await;
    let second = uploaded(&app, &ana).await;

    let id = send(&app, &ana, json!({ "images": [second, first] })).await;
    let d = detail(&app, &admin, id).await;
    let images = d["images"].as_array().unwrap();
    let ids: Vec<&Value> = images.iter().map(|i| &i["id"]).collect();
    assert_eq!(ids, [&json!(second), &json!(first)]);
    assert_eq!(d["image_count"], 2);
    assert!(
        images[0]["url"]
            .as_str()
            .unwrap()
            .starts_with(&s3.config().endpoint.unwrap())
    );
    assert_eq!(images[0]["content_type"], "image/webp");

    // O upload usado não serve outra vez.
    let (status, e) = post(&app, "/feedback", &ana, body(json!({ "images": [first] }))).await;
    assert_eq!(
        (status, e),
        (StatusCode::NOT_FOUND, err("feedback.upload_not_found"))
    );
}

#[tokio::test]
async fn an_upload_is_of_whoever_asked_and_must_arrive() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, _state, s3) = app_with_bucket(&db).await;
    let ana = user(&db, "Ana").await;
    let bia = user(&db, "Bia").await;

    let theirs = uploaded(&app, &bia).await;
    let (status, e) = post(&app, "/feedback", &ana, body(json!({ "images": [theirs] }))).await;
    assert_eq!(
        (status, e),
        (StatusCode::NOT_FOUND, err("feedback.upload_not_found"))
    );

    let (_, never_sent) = super::request_upload(&app, &ana, 1000).await;
    let missing = json!({ "images": [never_sent["id"]] });
    let (status, e) = post(&app, "/feedback", &ana, body(missing.clone())).await;
    assert_eq!(
        (status, e),
        (StatusCode::CONFLICT, err("feedback.upload_missing"))
    );

    // Chegou outro tamanho: o upload sai.
    let key = sqlx::query_scalar!(
        "select object_key from feedback_images where id = $1",
        never_sent["id"].as_i64().unwrap()
    )
    .fetch_one(&db)
    .await
    .unwrap();
    s3.put(&key, "image/webp", vec![1; 10]);
    let (status, e) = post(&app, "/feedback", &ana, body(missing.clone())).await;
    assert_eq!(
        (status, e),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            err("feedback.upload_invalid")
        )
    );
    let (status, e) = post(&app, "/feedback", &ana, body(missing)).await;
    assert_eq!(
        (status, e),
        (StatusCode::NOT_FOUND, err("feedback.upload_not_found"))
    );
    assert_eq!(queued(&db).await, [key]);

    let (status, e) = super::request_upload(&app, &ana, 2 * 1024 * 1024 + 1).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        e,
        json!({ "error": "feedback.size_invalid", "params": { "max": 2097152 } })
    );
}

#[tokio::test]
async fn sending_and_uploading_have_limits() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, _state, _s3) = app_with_bucket(&db).await;
    let ana = user(&db, "Ana").await;
    for _ in 0..5 {
        send(&app, &ana, json!({})).await;
    }
    let (status, e) = post(&app, "/feedback", &ana, body(json!({}))).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(e["error"], "feedback.too_many");
    assert_eq!(e["params"]["max"], 5);
    // Com o limite cheio, nem sobe imagem.
    let (status, e) = super::request_upload(&app, &ana, 10).await;
    assert_eq!(
        (status, &e["error"]),
        (StatusCode::TOO_MANY_REQUESTS, &json!("feedback.too_many"))
    );
    // A conta de cada pessoa é dela.
    let bia = user(&db, "Bia").await;
    send(&app, &bia, json!({})).await;

    for _ in 0..15 {
        let (status, _) = super::request_upload(&app, &bia, 10).await;
        assert_eq!(status, StatusCode::CREATED);
    }
    let (status, e) = super::request_upload(&app, &bia, 10).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        e,
        json!({ "error": "feedback.too_many_uploads", "params": { "max": 15 } })
    );
}
