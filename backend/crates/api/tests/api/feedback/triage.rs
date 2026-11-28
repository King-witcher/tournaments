//! Tratar o feedback na administração: só o superadmin vê, a lista por
//! estado, abrir marca como visto, nota, assumir (um ganha) e liberar,
//! excluir, e a conta excluída que deixa o feedback sem autor.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use super::*;
use crate::common::*;
use crate::screenshots::app_with_bucket;

#[tokio::test]
async fn only_a_superadmin_sees_the_area() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let ana = user(&db, "Ana").await;
    let root = superadmin(&db, "Root").await;
    let id = send(&app, &ana, json!({})).await;

    let (status, me) = get(&app, "/me", &root).await;
    assert_eq!(
        (status, &me["is_superadmin"]),
        (StatusCode::OK, &json!(true))
    );
    let (_, me) = get(&app, "/me", &ana).await;
    assert_eq!(me["is_superadmin"], false);

    let routes = [
        (Method::GET, "/admin/feedback".to_owned()),
        (Method::GET, format!("/admin/feedback/{id}")),
        (Method::DELETE, format!("/admin/feedback/{id}")),
        (Method::PUT, format!("/admin/feedback/{id}/status")),
        (Method::PUT, format!("/admin/feedback/{id}/note")),
        (Method::POST, format!("/admin/feedback/{id}/assignment")),
        (Method::POST, format!("/admin/feedback/{id}/seen")),
        (Method::DELETE, format!("/admin/feedback/{id}/assignment")),
        (Method::GET, "/admin/tenants".to_owned()),
        (Method::GET, "/admin/accounts".to_owned()),
        (Method::GET, "/admin/scanners".to_owned()),
        (Method::POST, "/admin/scanners/unban".to_owned()),
    ];
    let body = json!({ "status": "archived", "note": "x", "ip": "203.0.113.7" });
    for (method, uri) in routes {
        for who in [Some(&ana), None] {
            let answer = call(&app, method.clone(), &uri, who, Some(body.clone())).await;
            assert_eq!(
                answer,
                (StatusCode::NOT_FOUND, Value::Null),
                "{method} {uri}"
            );
        }
    }
    // Nada mudou.
    assert_eq!(detail(&app, &root, id).await["note"], Value::Null);
}

#[tokio::test]
async fn the_list_filters_by_status_newest_first() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let ana = user(&db, "Ana").await;
    let root = superadmin(&db, "Root").await;
    let avatar = "https://cdn.discordapp.com/avatars/1/a.png";
    sqlx::query!(
        "update users set avatar_url = $2 where id = $1",
        ana.id,
        avatar
    )
    .execute(&db)
    .await
    .unwrap();
    let first = send(&app, &ana, json!({ "title": "primeiro" })).await;
    let second = send(&app, &ana, json!({ "title": "segundo" })).await;
    let third = send(&app, &ana, json!({ "title": "terceiro" })).await;
    let fourth = send(&app, &ana, json!({ "title": "quarto" })).await;

    let status_of = |id: i64, status: &'static str| {
        let app = app.clone();
        let root = &root;
        async move {
            let uri = format!("/admin/feedback/{id}/status");
            let (code, _) = put(&app, &uri, root, json!({ "status": status })).await;
            assert_eq!(code, StatusCode::NO_CONTENT, "{status}");
        }
    };
    status_of(first, "archived").await;
    status_of(fourth, "resolved").await;
    let ids = |page: &Value| -> Vec<i64> {
        page["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["id"].as_i64().unwrap())
            .collect()
    };

    let (_, open) = get(&app, "/admin/feedback", &root).await;
    assert_eq!(ids(&open), [third, second]);
    assert_eq!(
        (&open["total"], &open["page_size"]),
        (&json!(2), &json!(25))
    );
    let item = &open["items"][0];
    assert_eq!(item["title"], "terceiro");
    assert_eq!(item["status"], "new");
    assert_eq!(
        item["author"],
        json!({ "user_id": ana.id, "display_name": "Ana", "avatar_url": avatar })
    );
    assert_eq!(item["images"], 0);

    let (_, archived) = get(&app, "/admin/feedback?status=archived", &root).await;
    assert_eq!(ids(&archived), [first]);
    let (_, resolved) = get(&app, "/admin/feedback?status=resolved", &root).await;
    assert_eq!(ids(&resolved), [fourth]);
    assert_eq!(resolved["items"][0]["status"], "resolved");
    let (_, all) = get(&app, "/admin/feedback?status=all", &root).await;
    assert_eq!(ids(&all), [fourth, third, second, first]);
    let (_, all) = get(&app, "/admin/feedback?status=all&page=2", &root).await;
    assert_eq!((ids(&all), &all["total"]), (vec![], &json!(4)));
    let (status, e) = get(&app, "/admin/feedback?page=0", &root).await;
    assert_eq!(
        (status, e),
        (StatusCode::BAD_REQUEST, err("request.invalid_query"))
    );

    // Ler não muda o estado; a página chama o `seen`, que não mexe no
    // arquivado nem no resolvido.
    assert_eq!(detail(&app, &root, second).await["status"], "new");
    for id in [first, second, fourth] {
        let (status, _) = post_empty(&app, &format!("/admin/feedback/{id}/seen"), &root).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }
    assert_eq!(detail(&app, &root, second).await["status"], "seen");
    assert_eq!(detail(&app, &root, first).await["status"], "archived");
    assert_eq!(detail(&app, &root, fourth).await["status"], "resolved");
    // Reabrir o resolvido é voltar a visto.
    status_of(fourth, "seen").await;
    let (_, seen) = get(&app, "/admin/feedback?status=seen", &root).await;
    assert_eq!(ids(&seen), [fourth, second]);
    let (status, e) = post_empty(&app, "/admin/feedback/999999/seen", &root).await;
    assert_eq!(
        (status, e),
        (StatusCode::NOT_FOUND, err("feedback.not_found"))
    );
}

#[tokio::test]
async fn the_note_is_kept_and_cleared() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let ana = user(&db, "Ana").await;
    let root = superadmin(&db, "Root").await;
    let id = send(&app, &ana, json!({})).await;
    let uri = format!("/admin/feedback/{id}/note");

    let (status, _) = put(
        &app,
        &uri,
        &root,
        json!({ "note": " Corrigido em 1aff30a8. " }),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        detail(&app, &root, id).await["note"],
        "Corrigido em 1aff30a8."
    );
    let (status, e) = put(&app, &uri, &root, json!({ "note": "a".repeat(5001) })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(e["error"], "feedback.note_invalid");
    put(&app, &uri, &root, json!({ "note": "" })).await;
    assert_eq!(detail(&app, &root, id).await["note"], Value::Null);
    let (status, e) = put(
        &app,
        "/admin/feedback/999999/note",
        &root,
        json!({ "note": "x" }),
    )
    .await;
    assert_eq!(
        (status, e),
        (StatusCode::NOT_FOUND, err("feedback.not_found"))
    );
}

#[tokio::test]
async fn one_wins_the_assignment_and_only_they_release_it() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let ana = user(&db, "Ana").await;
    let root = superadmin(&db, "Root").await;
    let other = superadmin(&db, "Outra").await;
    let id = send(&app, &ana, json!({})).await;
    let uri = format!("/admin/feedback/{id}/assignment");

    // Os dois clicam ao mesmo tempo: um ganha, o outro sabe quem.
    let (a, b) = tokio::join!(
        post_empty(&app, &uri, &root),
        post_empty(&app, &uri, &other)
    );
    let (winner, loser, won, lost) = if a.0 == StatusCode::OK {
        (&root, &other, a, b)
    } else {
        (&other, &root, b, a)
    };
    let name = if winner.id == root.id {
        "Root"
    } else {
        "Outra"
    };
    assert_eq!(
        won.1["assignee"],
        json!({ "user_id": winner.id, "display_name": name, "avatar_url": null })
    );
    assert_eq!(lost.0, StatusCode::CONFLICT);
    assert_eq!(
        lost.1,
        json!({ "error": "feedback.already_assigned", "params": { "name": name } })
    );
    assert_eq!(
        detail(&app, loser, id).await["assignee"]["user_id"],
        winner.id
    );
    // Assumir de novo o que já é seu não muda nada.
    let (status, _) = post_empty(&app, &uri, winner).await;
    assert_eq!(status, StatusCode::OK);

    // Qualquer superadmin libera (quem assumiu pode ter perdido o acesso), e
    // liberar o que ninguém assume não muda nada.
    let (status, _) = delete(&app, &uri, loser).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(detail(&app, winner, id).await["assignee"], Value::Null);
    let (status, _) = delete(&app, &uri, winner).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, body) = post_empty(&app, &uri, loser).await;
    assert_eq!(
        (status, &body["assignee"]["user_id"]),
        (StatusCode::OK, &json!(loser.id))
    );
    let (status, e) = delete(&app, "/admin/feedback/999999/assignment", winner).await;
    assert_eq!(
        (status, e),
        (StatusCode::NOT_FOUND, err("feedback.not_found"))
    );
}

#[tokio::test]
async fn deleting_sends_the_images_to_the_queue() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, _state, _s3) = app_with_bucket(&db).await;
    let ana = user(&db, "Ana").await;
    let root = superadmin(&db, "Root").await;
    let image = uploaded(&app, &ana).await;
    let id = send(&app, &ana, json!({ "images": [image] })).await;
    let key: String = sqlx::query_scalar("select object_key from feedback_images")
        .fetch_one(&db)
        .await
        .unwrap();

    let (status, _) = delete(&app, &format!("/admin/feedback/{id}"), &root).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(queued(&db).await, [key]);
    let (status, e) = get(&app, &format!("/admin/feedback/{id}"), &root).await;
    assert_eq!(
        (status, e),
        (StatusCode::NOT_FOUND, err("feedback.not_found"))
    );
}

#[tokio::test]
async fn a_deleted_account_leaves_the_feedback_without_author() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, _state, _s3) = app_with_bucket(&db).await;
    let ana = user(&db, "Ana").await;
    let root = superadmin(&db, "Root").await;
    let id = send(&app, &ana, json!({})).await;
    let (_, pending) = super::request_upload(&app, &ana, 10).await;
    let uri = format!("/admin/feedback/{id}/assignment");
    post_empty(&app, &uri, &root).await;

    let mut tx = db.begin().await.unwrap();
    api::auth::anonymize_account(&mut tx, ana.id).await.unwrap();
    tx.commit().await.unwrap();

    let d = detail(&app, &root, id).await;
    assert_eq!(d["author"], Value::Null);
    assert_eq!(d["message"], "O botão de enviar não responde.");
    assert_eq!(d["title"], "Enviar não responde");
    // O upload pendente saiu, para a fila.
    let left: i64 = sqlx::query_scalar("select count(*) from feedback_images")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(left, 0);
    assert_eq!(queued(&db).await.len(), 1);
    assert!(pending["id"].is_i64());
}
