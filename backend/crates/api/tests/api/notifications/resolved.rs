//! O aviso que pedia uma ação vira lido quando ela deixa de valer sem a pessoa
//! abrir a página dele: o mapa confirmado pelo prazo, a contestação resolvida
//! pela organização, a série decidida, o check-in feito da home ou fechado e o
//! chamado que outro assumiu. A contagem nova vai às abas (`unread`).

use api::realtime;
use axum::{Router, http::StatusCode};
use chrono::Utc;
use serde_json::json;

use crate::common::*;
use crate::matches::{
    COPA, MAPS, age, confirm, contest, copa, game, players, report, set_game, single, start,
};
use crate::realtime::{clear, outbox};
use crate::tickets::{desk, open, ticket_uri};

/// Os códigos das não lidas de `who`, da mais recente à mais antiga.
async fn unread(app: &Router, who: &User) -> Vec<String> {
    let (status, body) = get(app, "/me/notifications?read=false", who).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["notifications"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["notice"]["code"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn answered_games_and_decided_series_stop_asking() {
    let (db, _lease) = crate::db::test_db().await;
    let state = state(db.clone());
    let app = app_from(state.clone());
    let ana = user(&db, "Ana").await;
    create(&app, &ana, "quake-br").await;
    let p = players(&app, &db, &ana, 2).await;
    start(&app, &ana, copa(single(3, 3)), &[&p[0], &p[1]]).await;
    let (status, body) = report(&app, &p[0], "wb-1-1", 1, game("a", MAPS[0])).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    realtime::dispatch_once(&state).await.unwrap();
    assert_eq!(
        unread(&app, &p[1]).await,
        ["match.game_reported", "match.ready"]
    );

    // Sem resposta, o prazo confirma: o envio não espera mais o adversário.
    age(&db, 60).await;
    clear(&db).await;
    realtime::tick(&state, Utc::now()).await.unwrap();
    assert_eq!(unread(&app, &p[1]).await, ["match.ready"]);
    let count = json!({ "kind": "unread", "user": p[1].id, "count": 1 });
    assert!(outbox(&db).await.contains(&count));

    // Contestado: o envio sai das não lidas de quem contestou; a contestação,
    // das de quem enviou, quando a organização resolve.
    let (status, body) = report(&app, &p[0], "wb-1-1", 2, game("a", MAPS[1])).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    realtime::dispatch_once(&state).await.unwrap();
    let (status, body) = contest(&app, &p[1], "wb-1-1", 2, "O placar foi outro.").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    realtime::dispatch_once(&state).await.unwrap();
    assert_eq!(unread(&app, &p[1]).await, ["match.ready"]);
    assert_eq!(
        unread(&app, &p[0]).await,
        ["match.contest_received", "match.ready"]
    );
    let fixed = game("b", MAPS[1]);
    let (status, body) = set_game(&app, &ana, "wb-1-1", 2, fixed, Some("Conferido.")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(unread(&app, &p[0]).await, ["match.ready"]);

    // Decidida, a série não espera mais ninguém.
    let (status, body) = report(&app, &p[0], "wb-1-1", 3, game("a", MAPS[2])).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = confirm(&app, &p[1], "wb-1-1", 3).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(unread(&app, &p[0]).await, Vec::<String>::new());
    assert_eq!(unread(&app, &p[1]).await, Vec::<String>::new());
}

#[tokio::test]
async fn checking_in_or_closing_it_stops_asking() {
    let (db, _lease) = crate::db::test_db().await;
    let state = state(db.clone());
    let app = app_from(state.clone());
    let ana = user(&db, "Ana").await;
    create(&app, &ana, "quake-br").await;
    let p = players(&app, &db, &ana, 2).await;
    create_tournament(&app, &ana, duel("copa")).await;
    publish(&app, &ana, "copa").await;
    register(&app, "copa", &[&p[0], &p[1]]).await;
    let (status, body) = post_empty(&app, &format!("{COPA}/check-in/open"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    realtime::dispatch_once(&state).await.unwrap();
    assert_eq!(unread(&app, &p[0]).await, ["check_in.opened"]);

    // O check-in feito (da home, sem abrir o torneio) é só de quem o fez.
    let (status, body) = post_empty(&app, &format!("{COPA}/check-in"), &p[0]).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    assert_eq!(unread(&app, &p[0]).await, Vec::<String>::new());
    assert_eq!(unread(&app, &p[1]).await, ["check_in.opened"]);

    // Fechado, não pede mais nada de quem faltou.
    let (status, body) = delete(&app, &format!("{COPA}/check-in/open"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(unread(&app, &p[1]).await, Vec::<String>::new());
}

#[tokio::test]
async fn a_ticket_someone_took_stops_asking_the_others() {
    let (db, _lease) = crate::db::test_db().await;
    let d = desk(&db).await;
    let n = open(&d.app, &d.p1, "Adversário sumiu").await;
    realtime::dispatch_once(&d.state).await.unwrap();
    assert_eq!(unread(&d.app, &d.ori).await, ["ticket.opened"]);

    let uri = format!("{}/assignment", ticket_uri(n));
    let (status, body) = post_empty(&d.app, &uri, &d.ana).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    assert_eq!(unread(&d.app, &d.ori).await, Vec::<String>::new());
}
