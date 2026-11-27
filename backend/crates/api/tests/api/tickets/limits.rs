//! Os limites: chamados abertos por pessoa em cada torneio (fechar libera, e
//! reabrir conta), mensagens por hora de quem não é da organização e uploads
//! por hora.

use axum::http::StatusCode;
use serde_json::json;

use super::*;

#[tokio::test]
async fn each_person_has_a_few_open_tickets_per_tournament() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    for title in ["Um", "Dois", "Três"] {
        open(&d.app, &d.p1, title).await;
    }
    let full = (
        StatusCode::CONFLICT,
        json!({ "error": "ticket.too_many_open", "params": { "max": 3 } }),
    );
    let body = json!({ "title": "Quatro", "body": "x" });
    assert_eq!(open_with(&d.app, &d.p1, body.clone()).await, full);
    // Os outros continuam abrindo.
    open(&d.app, &d.p2, "Do P2").await;

    let (status, _) = post_empty(&d.app, &format!("{}/close", ticket_uri(1)), &d.p1).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(open_with(&d.app, &d.p1, body).await.0, StatusCode::CREATED);
    let reopen = format!("{}/reopen", ticket_uri(1));
    assert_eq!(post_empty(&d.app, &reopen, &d.p1).await, full);
    // A organização reabre mesmo assim.
    assert_eq!(
        post_empty(&d.app, &reopen, &d.ana).await.0,
        StatusCode::NO_CONTENT
    );
}

#[tokio::test]
async fn messages_per_hour_are_limited_outside_the_organization() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    let n = open(&d.app, &d.p1, "Spam").await;
    for i in 1..20 {
        say(&d.app, &d.p1, n, &format!("Mensagem {i}")).await;
    }
    let (status, body) = reply(&d.app, &d.p1, n, json!({ "body": "Mais uma" })).await;
    assert_eq!(
        (status, body),
        (
            StatusCode::TOO_MANY_REQUESTS,
            json!({ "error": "ticket.too_many_messages", "params": { "max": 20 } })
        )
    );
    // Abrir também conta.
    let (status, _) = open_with(&d.app, &d.p1, json!({ "title": "x", "body": "y" })).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    // Outra pessoa e a organização continuam escrevendo.
    open(&d.app, &d.p2, "Outro").await;
    for i in 0..25 {
        say(&d.app, &d.ana, n, &format!("Resposta {i}")).await;
    }
}

#[tokio::test]
async fn uploads_per_hour_are_limited() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    for _ in 0..30 {
        assert_eq!(
            request_upload(&d.app, &d.p1, 1000).await.0,
            StatusCode::CREATED
        );
    }
    let (status, body) = request_upload(&d.app, &d.p1, 1000).await;
    assert_eq!(
        (status, body),
        (
            StatusCode::TOO_MANY_REQUESTS,
            json!({ "error": "ticket.too_many_uploads", "params": { "max": 30 } })
        )
    );
    let (status, body) = request_upload(&d.app, &d.p2, 2 * 1024 * 1024 + 1).await;
    assert_eq!(
        (status, body),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({ "error": "ticket.image_size_invalid", "params": { "max": 2097152 } })
        )
    );
}

/// Quantos de `results` deram `status`.
fn count(results: &[(StatusCode, serde_json::Value)], status: StatusCode) -> usize {
    results.iter().filter(|(s, _)| *s == status).count()
}

#[tokio::test]
async fn simultaneous_requests_of_one_person_respect_the_limits() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    let body = json!({ "title": "Ao mesmo tempo", "body": "x" });
    let (a, b, c, e, f) = tokio::join!(
        open_with(&d.app, &d.p1, body.clone()),
        open_with(&d.app, &d.p1, body.clone()),
        open_with(&d.app, &d.p1, body.clone()),
        open_with(&d.app, &d.p1, body.clone()),
        open_with(&d.app, &d.p1, body.clone()),
    );
    let opened = [a, b, c, e, f];
    assert_eq!(count(&opened, StatusCode::CREATED), 3, "{opened:?}");
    assert_eq!(count(&opened, StatusCode::CONFLICT), 2, "{opened:?}");

    // Três aberturas e mais quinze mensagens: faltam duas para o teto.
    for i in 0..15 {
        say(&d.app, &d.p1, 1, &format!("Mensagem {i}")).await;
    }
    let text = json!({ "body": "Junto" });
    let (a, b, c, e) = tokio::join!(
        reply(&d.app, &d.p1, 1, text.clone()),
        reply(&d.app, &d.p1, 2, text.clone()),
        reply(&d.app, &d.p1, 3, text.clone()),
        reply(&d.app, &d.p1, 1, text.clone()),
    );
    let sent = [a, b, c, e];
    assert_eq!(count(&sent, StatusCode::NO_CONTENT), 2, "{sent:?}");
    assert_eq!(count(&sent, StatusCode::TOO_MANY_REQUESTS), 2, "{sent:?}");
}
