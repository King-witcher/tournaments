//! Assumir, liberar, fechar e reabrir. Dois organizadores assumindo ao mesmo
//! tempo: um assume e o outro recebe quem chegou antes. Fechado, ninguém
//! escreve; reabrem quem abriu e a organização.

use axum::http::StatusCode;
use serde_json::json;

use super::*;

fn action(number: i64, what: &str) -> String {
    format!("{}/{what}", ticket_uri(number))
}

#[tokio::test]
async fn two_organizers_assigning_at_once_get_one_assignee() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    let n = open(&d.app, &d.p1, "Adversário sumiu").await;
    let uri = action(n, "assignment");
    let (a, b) = tokio::join!(
        post_empty(&d.app, &uri, &d.ana),
        post_empty(&d.app, &uri, &d.ori)
    );
    let mut results = [a, b];
    results.sort_by_key(|(status, _)| *status);
    let [(won, _), (lost, body)] = results;
    assert_eq!((won, lost), (StatusCode::NO_CONTENT, StatusCode::CONFLICT));
    let assignee = ticket(&d.app, &d.ana, n).await["assignee"]["nickname"].clone();
    assert_eq!(
        body,
        json!({ "error": "ticket.already_assigned", "params": { "name": assignee } })
    );
    // Quem já assumiu, assume de novo sem erro.
    let me = if assignee == "Ana" { &d.ana } else { &d.ori };
    let other = if assignee == "Ana" { &d.ori } else { &d.ana };
    assert_eq!(post_empty(&d.app, &uri, me).await.0, StatusCode::NO_CONTENT);

    // Só quem assumiu libera; os outros continuam respondendo.
    let t = ticket(&d.app, other, n).await;
    assert_eq!(
        (&t["can"]["assign"], &t["can"]["release"]),
        (&json!(false), &json!(false))
    );
    say(&d.app, other, n, "Também estou vendo.").await;
    let (status, body) = delete(&d.app, &uri, other).await;
    assert_eq!(
        (status, body),
        (StatusCode::FORBIDDEN, err("ticket.not_assignee"))
    );
    assert_eq!(ticket(&d.app, me, n).await["can"]["release"], true);
    assert_eq!(delete(&d.app, &uri, me).await.0, StatusCode::NO_CONTENT);
    let t = ticket(&d.app, other, n).await;
    assert_eq!(
        (&t["assignee"], &t["assigned_at"]),
        (&json!(null), &json!(null))
    );
    assert_eq!(
        post_empty(&d.app, &uri, other).await.0,
        StatusCode::NO_CONTENT
    );
}

#[tokio::test]
async fn whoever_left_the_organization_no_longer_holds_the_ticket() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    let n = open(&d.app, &d.p1, "Ajuda").await;
    let uri = action(n, "assignment");
    assert_eq!(
        post_empty(&d.app, &uri, &d.ori).await.0,
        StatusCode::NO_CONTENT
    );
    let role = format!("/tenants/quake-br/members/{}/role", d.ori.id);
    let (status, _) = put(&d.app, &role, &d.ana, json!({ "role": "player" })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ticket(&d.app, &d.ana, n).await["assignee"], json!(null));
    assert_eq!(
        post_empty(&d.app, &uri, &d.ana).await.0,
        StatusCode::NO_CONTENT
    );
}

#[tokio::test]
async fn closed_tickets_take_no_messages_until_reopened() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    let n = open(&d.app, &d.p1, "Resolvido sozinho").await;
    assert_eq!(
        post_empty(&d.app, &action(n, "close"), &d.p1).await.0,
        StatusCode::NO_CONTENT
    );
    // Fechar de novo não muda nada.
    assert_eq!(
        post_empty(&d.app, &action(n, "close"), &d.ana).await.0,
        StatusCode::NO_CONTENT
    );
    let t = ticket(&d.app, &d.ana, n).await;
    assert_eq!(
        (&t["status"], &t["closed_by"]["nickname"]),
        (&json!("closed"), &json!("P1"))
    );
    assert_eq!(
        t["can"],
        json!({ "reply": false, "assign": false, "release": false, "close": false, "reopen": true })
    );

    let closed = (StatusCode::CONFLICT, err("ticket.closed"));
    assert_eq!(
        reply(&d.app, &d.p1, n, json!({ "body": "Voltou." })).await,
        closed
    );
    assert_eq!(
        reply(&d.app, &d.ana, n, json!({ "body": "Ok." })).await,
        closed
    );
    assert_eq!(
        post_empty(&d.app, &action(n, "assignment"), &d.ana).await,
        closed
    );

    assert_eq!(
        post_empty(&d.app, &action(n, "reopen"), &d.p1).await.0,
        StatusCode::NO_CONTENT
    );
    say(&d.app, &d.p1, n, "Voltou.").await;
    assert_eq!(
        post_empty(&d.app, &action(n, "close"), &d.ori).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        ticket(&d.app, &d.p1, n).await["closed_by"]["nickname"],
        "Ori"
    );
    assert_eq!(
        post_empty(&d.app, &action(n, "reopen"), &d.ana).await.0,
        StatusCode::NO_CONTENT
    );
    let t = ticket(&d.app, &d.p1, n).await;
    assert_eq!(
        (&t["status"], &t["closed_at"]),
        (&json!("open"), &json!(null))
    );
}
