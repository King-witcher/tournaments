//! O próprio torneio: criar, o PATCH com o antes/depois, a capa, as
//! traduções, o ciclo (publicar, check-in, iniciar e desfazer) e a exclusão,
//! que não apaga o registro.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use super::{actor, codes, log, one};
use crate::common::*;
use crate::images::{app_with_bucket, attach, put_to_bucket, request};

const COPA: &str = "/tenants/quake-br/tournaments/copa";

#[tokio::test]
async fn creating_editing_and_publishing() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let caio = organizer(&app, &db, &ana, "Caio").await;
    create_tournament(&app, &caio, duel("copa")).await;
    let edit = json!({
        "name": "Copa de Novembro",
        "max_participants": 32,
        "rules": "x".repeat(300),
        "check_in": false,
    });
    let (status, body) = patch(&app, COPA, &caio, edit.clone()).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // O mesmo de novo (o formulário inteiro reenviado) não muda nada.
    let (status, body) = patch(&app, COPA, &caio, edit).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    publish(&app, &ana, "copa").await;
    let (status, body) = call(
        &app,
        Method::DELETE,
        &format!("{COPA}/publish"),
        Some(&caio),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let items = log(&app, &ana, "copa").await;
    assert_eq!(
        codes(&items),
        [
            "tournament.unpublished",
            "tournament.published",
            "tournament.settings_changed",
            "tournament.created",
        ]
    );
    let created = one(&items, "tournament.created");
    assert_eq!(actor(created), caio.id);
    assert_eq!(created["origin"], "user");
    // O nome do momento: o torneio ainda se chamava assim.
    assert_eq!(
        (
            &created["tournament"]["slug"],
            &created["tournament"]["label"]
        ),
        (&json!("copa"), &json!("Copa de Outubro"))
    );
    assert_eq!(created["tenant"]["label"], "Tenant quake-br");
    assert_eq!(created["target"], Value::Null);
    let changed = one(&items, "tournament.settings_changed");
    assert_eq!(changed["tournament"]["label"], "Copa de Novembro");
    assert_eq!(
        changed["changes"],
        json!({
            "name": { "from": "Copa de Outubro", "to": "Copa de Novembro" },
            "max_participants": { "from": 16, "to": 32 },
            // Regras longas: mudou, sem os valores.
            "rules": {},
            "check_in": { "from": true, "to": false },
        })
    );
    assert_eq!(actor(one(&items, "tournament.published")), ana.id);
    assert_eq!(actor(one(&items, "tournament.unpublished")), caio.id);

    // Criado já publicado: as duas ações.
    create_tournament(&app, &caio, with(duel("liga"), json!({ "publish": true }))).await;
    assert_eq!(
        codes(&log(&app, &ana, "liga").await),
        ["tournament.published", "tournament.created"]
    );
}

#[tokio::test]
async fn the_cover_is_a_setting_without_values() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, _, _s3, ana) = app_with_bucket(&db).await;
    create_tournament(&app, &ana, duel("copa")).await;
    let cover = format!("{COPA}/cover");
    let (status, upload) = request(&app, &ana, &cover, 1000).await;
    assert_eq!(status, StatusCode::CREATED, "{upload}");
    assert_eq!(put_to_bucket(&upload, vec![7; 1000]).await, StatusCode::OK);
    let (status, body) = attach(&app, &ana, &cover, &upload["id"]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    for _ in 0..2 {
        // Sem capa, tirar de novo não muda nada.
        let (status, body) = delete(&app, &cover, &ana).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    }

    let items = log(&app, &ana, "copa").await;
    assert_eq!(
        codes(&items),
        [
            "tournament.settings_changed",
            "tournament.settings_changed",
            "tournament.created"
        ]
    );
    for item in &items[..2] {
        assert_eq!(item["changes"], json!({ "cover": {} }));
    }
}

#[tokio::test]
async fn translations_record_the_locale() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    create_tournament(&app, &ana, duel("copa")).await;
    let es = format!("{COPA}/translations/es");
    for name in ["Copa de Octubre", "Copa de Octubre", "Copa del Otoño"] {
        let (status, body) = put(&app, &es, &ana, json!({ "name": name })).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let (status, body) = delete(&app, &es, &ana).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    let items = log(&app, &ana, "copa").await;
    let translated: Vec<(&Value, &Value)> = items
        .iter()
        .filter(|i| i["action"] == "tournament.translation_changed")
        .map(|i| (&i["details"], &i["changes"]))
        .collect();
    // A repetida não grava.
    assert_eq!(
        translated,
        [
            (&json!({ "locale": "es", "removed": true }), &json!({})),
            (
                &json!({ "locale": "es", "removed": false }),
                &json!({ "name": { "from": "Copa de Octubre", "to": "Copa del Otoño" } })
            ),
            (
                &json!({ "locale": "es", "removed": false }),
                &json!({
                    "name": { "from": null, "to": "Copa de Octubre" },
                    "description": { "from": null, "to": "" },
                    "rules": { "from": null, "to": "" },
                })
            ),
        ]
    );
}

#[tokio::test]
async fn the_lifecycle_is_recorded_by_whoever_moved_it() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    let caio = organizer(&app, &db, &ana, "Caio").await;
    let davi = member(&app, &db, &ana, "Davi").await;
    create_tournament(&app, &ana, duel("copa")).await;
    publish(&app, &ana, "copa").await;
    register(&app, "copa", &[&bia, &davi]).await;
    open_check_in(&app, &caio, "copa").await;
    let (status, body) = call(
        &app,
        Method::DELETE,
        &format!("{COPA}/check-in/open"),
        Some(&caio),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    open_check_in(&app, &ana, "copa").await;
    for who in [&bia, &davi] {
        let (status, body) = post_empty(&app, &format!("{COPA}/check-in"), who).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    }
    let (status, body) = post_empty(&app, &format!("{COPA}/start"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = call(
        &app,
        Method::DELETE,
        &format!("{COPA}/start"),
        Some(&caio),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let items = log(&app, &ana, "copa").await;
    // O check-in próprio não entra: é ação de jogador.
    assert_eq!(
        codes(&items),
        [
            "tournament.start_undone",
            "tournament.started",
            "tournament.check_in_opened",
            "tournament.check_in_closed",
            "tournament.check_in_opened",
            "participant.registered",
            "participant.registered",
            "tournament.published",
            "tournament.created",
        ]
    );
    let who: Vec<&Value> = items[..5].iter().map(actor).collect();
    assert_eq!(
        who,
        [
            &json!(caio.id),
            &json!(ana.id),
            &json!(ana.id),
            &json!(caio.id),
            &json!(caio.id)
        ]
    );
}

#[tokio::test]
async fn a_deleted_tournament_stays_in_the_log() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    create_tournament(&app, &ana, duel("copa")).await;
    publish(&app, &ana, "copa").await;
    let body = json!({ "confirm_slug": "copa" });
    let (status, body) = call(&app, Method::DELETE, COPA, Some(&ana), Some(body)).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let gone: i64 = sqlx::query_scalar("select count(*) from tournaments")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(gone, 0);

    // O torneio saiu (o slug não existe mais), e os eventos ficam com o nome.
    let (status, page) = get(&app, "/tenants/quake-br/audit?action=tournament", &ana).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let items = page["items"].as_array().unwrap();
    assert_eq!(
        codes(items),
        [
            "tournament.deleted",
            "tournament.published",
            "tournament.created"
        ]
    );
    for item in items {
        assert_eq!(
            item["tournament"],
            json!({ "id": null, "slug": null, "label": "Copa de Outubro" }),
            "{item}"
        );
    }
    assert_eq!(actor(&items[0]), ana.id);
}
