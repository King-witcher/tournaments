//! Os inscritos: a própria pessoa entra e sai, a organização inscreve, tira e
//! faz o check-in por alguém (o próprio não entra), a desistência e a saída
//! da comunidade, que o sistema grava.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use super::{actor, all, codes, log, one};
use crate::common::*;
use crate::matches::{COPA, copa, players, single, start};

/// O alvo, uma pessoa: `(type, id)`.
fn target(item: &Value) -> (&Value, &Value) {
    (&item["target"]["type"], &item["target"]["id"])
}

#[tokio::test]
async fn registering_leaving_adding_and_removing() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    let davi = member(&app, &db, &ana, "Davi").await;
    let eva = member(&app, &db, &ana, "Eva").await;
    create_tournament(&app, &ana, duel("copa")).await;
    publish(&app, &ana, "copa").await;
    register(&app, "copa", &[&bia]).await;
    for _ in 0..2 {
        // Sem inscrição, sair de novo não muda nada.
        let uri = format!("{COPA}/registration");
        let (status, body) = call(&app, Method::DELETE, &uri, Some(&bia), None).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    }
    let (status, body) = get(&app, &format!("{COPA}/invite"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    join(&app, &eva, body["token"].as_str().unwrap()).await;
    let add = json!({ "user_id": davi.id });
    let (status, body) = post(&app, &format!("{COPA}/participants"), &ana, add).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let uri = format!("{COPA}/participants/{}", davi.id);
    let (status, body) = delete(&app, &uri, &ana).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    let items = log(&app, &ana, "copa").await;
    assert_eq!(
        codes(&items)[..5],
        [
            "participant.removed",
            "participant.added",
            "participant.registered",
            "participant.unregistered",
            "participant.registered",
        ]
    );
    let who: Vec<(&Value, (&Value, &Value))> =
        items[..5].iter().map(|i| (actor(i), target(i))).collect();
    let user = json!("user");
    assert_eq!(
        who,
        [
            (&json!(ana.id), (&user, &json!(davi.id))),
            (&json!(ana.id), (&user, &json!(davi.id))),
            (&json!(eva.id), (&user, &json!(eva.id))),
            (&json!(bia.id), (&user, &json!(bia.id))),
            (&json!(bia.id), (&user, &json!(bia.id))),
        ]
    );
    // Pelo link do torneio, com o caminho.
    assert_eq!(items[2]["details"], json!({ "via": "invite" }));
    assert_eq!(items[4]["details"], json!({}));
    // O nome da pessoa é lido na hora, nunca copiado.
    assert_eq!(items[0]["target"]["label"], Value::Null);
    assert_eq!(items[0]["target"]["name"], "Davi");
}

#[tokio::test]
async fn the_organization_checks_in_for_someone() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    let davi = member(&app, &db, &ana, "Davi").await;
    create_tournament(&app, &ana, duel("copa")).await;
    publish(&app, &ana, "copa").await;
    register(&app, "copa", &[&ana, &bia, &davi]).await;
    open_check_in(&app, &ana, "copa").await;
    // O próprio, pela rota dele ou pela da organização, não entra.
    let (status, body) = post_empty(&app, &format!("{COPA}/check-in"), &davi).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let own = format!("{COPA}/participants/{}/check-in", ana.id);
    assert_eq!(put_empty(&app, &own, &ana).await.0, StatusCode::NO_CONTENT);
    let uri = format!("{COPA}/participants/{}/check-in", bia.id);
    for _ in 0..2 {
        // O segundo não muda nada.
        assert_eq!(put_empty(&app, &uri, &ana).await.0, StatusCode::NO_CONTENT);
    }
    for _ in 0..2 {
        assert_eq!(delete(&app, &uri, &ana).await.0, StatusCode::NO_CONTENT);
    }

    let items = log(&app, &ana, "copa").await;
    assert_eq!(
        codes(&items)[..3],
        [
            "participant.check_in_undone",
            "participant.checked_in",
            "tournament.check_in_opened",
        ]
    );
    for item in &items[..2] {
        assert_eq!(
            (actor(item), target(item)),
            (&json!(ana.id), (&json!("user"), &json!(bia.id)))
        );
    }
}

#[tokio::test]
async fn withdrawing_from_the_duel() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    start(
        &app,
        &ana,
        copa(single(1, 1)),
        &[&p[0], &p[1], &p[2], &p[3]],
    )
    .await;
    let (status, body) = post_empty(&app, &format!("{COPA}/withdrawal"), &p[0]).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let team = team_ids(&app, &ana, "copa", &[&p[1]]).await[0];
    let uri = format!("{COPA}/teams/{team}/withdrawal");
    for _ in 0..2 {
        // Marcar de novo não muda nada.
        let (status, body) = post_empty(&app, &uri, &ana).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    }

    let items = log(&app, &ana, "copa").await;
    let withdrew = all(&items, "participant.withdrew");
    // No duelo, o time é o jogador: o alvo é a pessoa.
    let who: Vec<(&Value, (&Value, &Value))> =
        withdrew.iter().map(|i| (actor(i), target(i))).collect();
    assert_eq!(
        who,
        [
            (&json!(ana.id), (&json!("user"), &json!(p[1].id))),
            (&json!(p[0].id), (&json!("user"), &json!(p[0].id))),
        ]
    );
}

#[tokio::test]
async fn leaving_the_community_is_recorded_by_the_system() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 3).await;
    start(&app, &ana, copa(single(1, 1)), &[&p[0], &p[1], &p[2]]).await;
    create_tournament(&app, &ana, duel("liga")).await;
    publish(&app, &ana, "liga").await;
    register(&app, "liga", &[&p[1]]).await;
    let (status, body) = delete(&app, "/tenants/quake-br/me", &p[1]).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    let check = |item: &Value, who: &crate::common::User| {
        assert_eq!(
            (&item["origin"], &item["actor"], target(item)),
            (
                &json!("system"),
                &Value::Null,
                (&json!("user"), &json!(who.id))
            ),
            "{item}"
        );
    };
    // No andamento, desiste; no que não começou, sai da inscrição.
    check(
        one(&log(&app, &ana, "copa").await, "participant.withdrew"),
        &p[1],
    );
    check(
        one(&log(&app, &ana, "liga").await, "participant.unregistered"),
        &p[1],
    );
}
