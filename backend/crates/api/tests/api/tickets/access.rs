//! Quem vê: só quem abriu e a organização. Outro jogador, também o citado
//! no chamado e o adversário da série dele, recebe "não encontrado" em tudo.
//! O rascunho só a organização vê, como o torneio.

use axum::http::StatusCode;
use serde_json::json;

use super::*;

#[tokio::test]
async fn only_the_author_and_the_organization_see_a_ticket() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    // A denúncia contra o adversário da série.
    let body = json!({ "title": "P2 xingou no chat", "body": "Captura anexa.", "match": "wb-1-1" });
    let (status, _) = open_with(&d.app, &d.p1, body).await;
    assert_eq!(status, StatusCode::CREATED);
    open(&d.app, &d.bia, "Não consigo entrar").await;

    assert_eq!(listed(&d.app, &d.p1).await, [1]);
    assert_eq!(listed(&d.app, &d.bia).await, [2]);
    assert_eq!(listed(&d.app, &d.p2).await, Vec::<i64>::new());
    assert_eq!(listed(&d.app, &d.ori).await, [2, 1]);
    assert_eq!(listed(&d.app, &d.ana).await, [2, 1]);

    let missing = (StatusCode::NOT_FOUND, err("ticket.not_found"));
    let uri = ticket_uri(1);
    assert_eq!(get(&d.app, &uri, &d.p2).await, missing);
    assert_eq!(get(&d.app, &uri, &d.bia).await, missing);
    assert_eq!(
        reply(&d.app, &d.p2, 1, json!({ "body": "Mentira." })).await,
        missing
    );
    for action in ["close", "reopen"] {
        let (status, body) = post_empty(&d.app, &format!("{uri}/{action}"), &d.p2).await;
        assert_eq!((status, body), missing, "{action}");
    }
    let (status, body) = post_empty(&d.app, &format!("{uri}/assignment"), &d.p2).await;
    assert_eq!(
        (status, body),
        (StatusCode::FORBIDDEN, err("tenant.forbidden"))
    );
    assert_eq!(get(&d.app, &ticket_uri(9), &d.ana).await, missing);
    assert_eq!(
        ticket(&d.app, &d.ori, 1).await["messages"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test]
async fn a_draft_has_tickets_only_for_the_organization() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    create_tournament(&d.app, &d.ana, duel("liga")).await;
    let uri = "/tenants/quake-br/tournaments/liga/tickets";
    let body = json!({ "title": "Teste", "body": "Só a organização." });
    let (status, _) = post(&d.app, uri, &d.ori, body.clone()).await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, got) = post(&d.app, uri, &d.p1, body).await;
    assert_eq!(
        (status, got),
        (StatusCode::NOT_FOUND, err("tournament.not_found"))
    );
    let (status, got) = get(&d.app, uri, &d.p1).await;
    assert_eq!(
        (status, got),
        (StatusCode::NOT_FOUND, err("tournament.not_found"))
    );
}
