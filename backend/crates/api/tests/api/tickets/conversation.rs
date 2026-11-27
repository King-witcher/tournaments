//! Abrir e conversar: o chamado nasce aberto com a descrição como primeira
//! mensagem, numerado por torneio; as respostas entram na ordem; a lista põe
//! os abertos primeiro; a série fica só para a organização.

use axum::http::StatusCode;
use serde_json::json;

use super::*;

#[tokio::test]
async fn opening_numbers_the_ticket_and_the_description_is_the_first_message() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    let body = json!({ "title": "  Servidor caiu  ", "body": "Caiu no meio.\r\nDuas vezes." });
    let (status, created) = open_with(&d.app, &d.p1, body).await;
    assert_eq!(
        (status, created),
        (StatusCode::CREATED, json!({ "number": 1 }))
    );
    assert_eq!(open(&d.app, &d.bia, "Outro").await, 2);

    let t = ticket(&d.app, &d.p1, 1).await;
    assert_eq!(t["title"], "Servidor caiu");
    assert_eq!(t["status"], "open");
    assert_eq!(t["mine"], true);
    assert_eq!(t["author"]["nickname"], "P1");
    assert_eq!(t["assignee"], json!(null));
    let messages = t["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0]["body"], "Caiu no meio.\nDuas vezes.");
    assert_eq!(messages[0]["by_author"], true);
    assert_eq!(messages[0]["images"], json!([]));
    let can = &t["can"];
    assert_eq!(
        (&can["reply"], &can["assign"], &can["close"], &can["reopen"]),
        (&json!(true), &json!(false), &json!(true), &json!(false))
    );

    say(&d.app, &d.ori, 1, "Vamos ver.").await;
    say(&d.app, &d.p1, 1, "Obrigado.").await;
    let t = ticket(&d.app, &d.ana, 1).await;
    let who: Vec<(&str, bool)> = t["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            (
                m["author"]["nickname"].as_str().unwrap(),
                m["by_author"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(who, [("P1", true), ("Ori", false), ("P1", true)]);
    assert_eq!(t["can"]["assign"], true);
}

#[tokio::test]
async fn the_list_puts_open_tickets_first_and_the_latest_on_top() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    for title in ["Um", "Dois", "Três"] {
        open(&d.app, &d.p1, title).await;
    }
    say(&d.app, &d.p1, 1, "Mais uma coisa.").await;
    let (status, _) = post_empty(&d.app, &format!("{}/close", ticket_uri(3)), &d.p1).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(listed(&d.app, &d.p1).await, [1, 2, 3]);

    let (_, list) = get(&d.app, TICKETS, &d.ana).await;
    assert_eq!(list["organizer"], true);
    let first = &list["tickets"][0];
    assert_eq!(first["author"]["nickname"], "P1");
    assert_eq!(first["last_message_by_author"], true);
    assert_eq!(first["mine"], false);
    assert_eq!(list["tickets"][2]["status"], "closed");
}

#[tokio::test]
async fn the_series_goes_with_the_ticket_for_the_organization_only() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    let body = json!({ "title": "Placar errado", "body": "Olhem a série.", "match": "wb-1-1" });
    let (status, _) = open_with(&d.app, &d.p1, body).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(ticket(&d.app, &d.p1, 1).await["series"], json!(null));
    assert_eq!(
        ticket(&d.app, &d.ori, 1).await["series"],
        json!({ "key": "wb-1-1", "single": true })
    );

    // A série tem de existir neste torneio.
    for key in ["wb-9-1", "lb-1-1", "s2-wb-1-1", "nada"] {
        let body = json!({ "title": "x", "body": "y", "match": key });
        let (status, body) = open_with(&d.app, &d.p1, body).await;
        assert_eq!(
            (status, body),
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                err("ticket.match_not_found")
            ),
            "{key}"
        );
    }
    // Num torneio que não começou, não há série nenhuma.
    create_tournament(&d.app, &d.ana, duel("liga")).await;
    publish(&d.app, &d.ana, "liga").await;
    let body = json!({ "title": "x", "body": "y", "match": "wb-1-1" });
    let (status, body) = post(
        &d.app,
        "/tenants/quake-br/tournaments/liga/tickets",
        &d.p1,
        body,
    )
    .await;
    assert_eq!(
        (status, body),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            err("ticket.match_not_found")
        )
    );
}

#[tokio::test]
async fn the_texts_are_checked() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    let long_title = "a".repeat(121);
    let long_body = "a".repeat(4001);
    for (body, code, max) in [
        (
            json!({ "title": " ", "body": "y" }),
            "ticket.title_invalid",
            120,
        ),
        (
            json!({ "title": long_title, "body": "y" }),
            "ticket.title_invalid",
            120,
        ),
        (
            json!({ "title": "x", "body": "  " }),
            "ticket.body_invalid",
            4000,
        ),
        (
            json!({ "title": "x", "body": long_body }),
            "ticket.body_invalid",
            4000,
        ),
        (
            json!({ "title": "x", "body": "y", "images": [1, 2, 3, 4, 5] }),
            "ticket.too_many_images",
            4,
        ),
    ] {
        let (status, got) = open_with(&d.app, &d.p1, body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{got}");
        assert_eq!(got, json!({ "error": code, "params": { "max": max } }));
    }
    assert_eq!(listed(&d.app, &d.p1).await, Vec::<i64>::new());
}
