//! Os avisos (sininho e Web Push, nunca o Discord): o chamado novo vai à
//! organização, a mensagem de quem abriu a quem assumiu (sem ninguém, à
//! organização), a resposta, o fechamento e a reabertura da organização a
//! quem abriu; toda mudança recarrega a organização e quem abriu pelo canal
//! deles. E as pendências da organização na home.

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::*;
use crate::realtime::{clear, ids, me, notices, outbox};

async fn heard(db: &PgPool) -> Vec<(String, Vec<i64>, Value)> {
    let events = outbox(db).await;
    clear(db).await;
    notices(&events)
}

fn notice(code: &str, to: &[&User], player: &str) -> (String, Vec<i64>, Value) {
    (
        code.to_owned(),
        ids(to),
        json!({ "tournament": "Copa de Outubro", "ticket": 1, "title": "Lag", "player": player }),
    )
}

#[tokio::test]
async fn each_change_reaches_who_has_to_act() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    clear(&db).await;
    open(&d.app, &d.p1, "Lag").await;
    let events = outbox(&db).await;
    assert!(events.contains(&me(&ids(&[&d.ana, &d.ori, &d.p1]))));
    let path = events.iter().find(|e| e["kind"] == "notice").unwrap()["notice"]["path"].clone();
    assert_eq!(path, "/quake-br/copa/tickets/1");
    assert_eq!(
        heard(&db).await,
        [notice("ticket.opened", &[&d.ana, &d.ori], "P1")]
    );

    say(&d.app, &d.p1, 1, "Ainda.").await;
    assert_eq!(
        heard(&db).await,
        [notice("ticket.author_replied", &[&d.ana, &d.ori], "P1")]
    );
    say(&d.app, &d.ori, 1, "Vendo.").await;
    assert_eq!(
        heard(&db).await,
        [notice("ticket.staff_replied", &[&d.p1], "Ori")]
    );

    let (status, _) = post_empty(&d.app, &format!("{}/assignment", ticket_uri(1)), &d.ana).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(heard(&db).await, []);
    say(&d.app, &d.p1, 1, "Alô?").await;
    assert_eq!(
        heard(&db).await,
        [notice("ticket.author_replied", &[&d.ana], "P1")]
    );

    for (action, code) in [("close", "ticket.closed"), ("reopen", "ticket.reopened")] {
        let (status, _) = post_empty(&d.app, &format!("{}/{action}", ticket_uri(1)), &d.ana).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        assert_eq!(heard(&db).await, [notice(code, &[&d.p1], "Ana")]);
    }
    // Quem abriu fecha e reabre sem avisar ninguém; a organização recarrega.
    let (status, _) = post_empty(&d.app, &format!("{}/close", ticket_uri(1)), &d.p1).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let events = outbox(&db).await;
    assert_eq!(notices(&events), []);
    assert!(events.contains(&me(&ids(&[&d.ana, &d.ori, &d.p1]))));
}

#[tokio::test]
async fn an_organizer_opening_a_ticket_is_not_told_about_it() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    clear(&db).await;
    open(&d.app, &d.ori, "Lag").await;
    assert_eq!(
        heard(&db).await,
        [notice("ticket.opened", &[&d.ana], "Ori")]
    );
    say(&d.app, &d.ana, 1, "Certo.").await;
    assert_eq!(
        heard(&db).await,
        [notice("ticket.staff_replied", &[&d.ori], "Ana")]
    );
}

/// Os chamados em `GET /me/organizing` de `who`: `(número, assumido por ele)`.
async fn pending(d: &Desk, who: &User) -> Vec<(i64, bool)> {
    let (status, body) = get(&d.app, "/me/organizing", who).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["tickets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                t["number"].as_i64().unwrap(),
                t["assigned_to_me"].as_bool().unwrap(),
            )
        })
        .collect()
}

#[tokio::test]
async fn the_organization_home_lists_unassigned_tickets_and_answers_to_read() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    open(&d.app, &d.p1, "Um").await;
    open(&d.app, &d.p2, "Dois").await;
    open(&d.app, &d.ori, "Do Ori").await;
    assert_eq!(
        pending(&d, &d.ana).await,
        [(1, false), (2, false), (3, false)]
    );
    assert_eq!(pending(&d, &d.ori).await, [(1, false), (2, false)]);
    assert_eq!(pending(&d, &d.p1).await, []);

    let (_, body) = get(&d.app, "/me/organizing", &d.ana).await;
    let first = &body["tickets"][0];
    assert_eq!(
        (&first["title"], &first["author"]),
        (&json!("Um"), &json!("P1"))
    );
    assert_eq!(first["tournament"]["slug"], "copa");

    // Assumido: sai da lista dos outros e fica na de quem assumiu só com a
    // última mensagem de quem abriu.
    let (status, _) = post_empty(&d.app, &format!("{}/assignment", ticket_uri(1)), &d.ana).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(pending(&d, &d.ori).await, [(2, false)]);
    assert_eq!(
        pending(&d, &d.ana).await,
        [(1, true), (2, false), (3, false)]
    );
    say(&d.app, &d.ana, 1, "Pode deixar.").await;
    assert_eq!(pending(&d, &d.ana).await, [(2, false), (3, false)]);
    say(&d.app, &d.p1, 1, "Valeu.").await;
    assert_eq!(
        pending(&d, &d.ana).await,
        [(2, false), (3, false), (1, true)]
    );
    let (status, _) = post_empty(&d.app, &format!("{}/close", ticket_uri(1)), &d.p1).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(pending(&d, &d.ana).await, [(2, false), (3, false)]);
}

#[tokio::test]
async fn the_author_reopening_calls_whoever_took_it_back() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    open(&d.app, &d.p1, "Lag").await;
    let uri = |action: &str| format!("{}/{action}", ticket_uri(1));
    assert_eq!(
        post_empty(&d.app, &uri("assignment"), &d.ori).await.0,
        StatusCode::NO_CONTENT
    );
    say(&d.app, &d.ori, 1, "Resolvido.").await;
    assert_eq!(
        post_empty(&d.app, &uri("close"), &d.ori).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(pending(&d, &d.ori).await, []);
    clear(&db).await;

    assert_eq!(
        post_empty(&d.app, &uri("reopen"), &d.p1).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        heard(&db).await,
        [notice("ticket.author_reopened", &[&d.ori], "P1")]
    );
    assert_eq!(pending(&d, &d.ori).await, [(1, true)]);
    let (_, body) = get(&d.app, "/me/organizing", &d.ori).await;
    assert_eq!(body["tickets"][0]["reopened"], true);
    // A resposta de quem assumiu tira de novo.
    say(&d.app, &d.ori, 1, "Vendo de novo.").await;
    assert_eq!(pending(&d, &d.ori).await, []);

    // Sem ninguém assumido, a reabertura vai à organização.
    let (status, _) = delete(&d.app, &uri("assignment"), &d.ori).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        post_empty(&d.app, &uri("close"), &d.p1).await.0,
        StatusCode::NO_CONTENT
    );
    clear(&db).await;
    assert_eq!(
        post_empty(&d.app, &uri("reopen"), &d.p1).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        heard(&db).await,
        [notice("ticket.author_reopened", &[&d.ana, &d.ori], "P1")]
    );
}

#[tokio::test]
async fn whoever_left_the_community_is_not_told() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    let n = open(&d.app, &d.bia, "Lag").await;
    let (status, _) = delete(
        &d.app,
        &format!("/tenants/quake-br/members/{}", d.bia.id),
        &d.ana,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    clear(&db).await;
    say(&d.app, &d.ori, n, "Ainda precisa?").await;
    let events = outbox(&db).await;
    assert_eq!(notices(&events), []);
    assert!(events.contains(&me(&ids(&[&d.ana, &d.ori]))));
}
