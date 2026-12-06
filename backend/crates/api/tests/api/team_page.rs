//! A página do time no torneio: o time, quem já jogou por ele, a situação e
//! as séries, antes e depois do início.

use axum::http::StatusCode;
use serde_json::{Value, json};

use crate::common::*;
use crate::matches::{COPA, confirm, copa, game, players, report};
use crate::teams::{formed, tdm};

async fn page(app: &axum::Router, who: &User, team: i64) -> Value {
    let (status, body) = get(app, &format!("{COPA}/teams/{team}"), who).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

fn ids(list: &Value) -> Vec<i64> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|m| m["user_id"].as_i64().unwrap())
        .collect()
}

fn keys(page: &Value) -> Vec<&str> {
    page["series"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["match"]["key"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn the_team_page_follows_the_team_through_the_bracket() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 9).await;
    let who: Vec<&User> = p[..8].iter().collect();

    // Antes do início: o time e os jogadores, sem situação nem séries.
    let teams = formed(&app, &ana, tdm(2, json!({})), 2, &who).await;
    let before = page(&app, &p[0], teams[0]).await;
    assert_eq!(ids(&before["team"]["members"]), [p[0].id, p[1].id]);
    assert_eq!(before["situation"], Value::Null);
    assert_eq!(keys(&before), Vec::<&str>::new());
    // Um id que não é time do torneio.
    assert_eq!(
        get(&app, &format!("{COPA}/teams/{}", teams[3] + 100), &p[0]).await,
        (StatusCode::NOT_FOUND, err("team.not_found"))
    );
    register(&app, "copa", &[&p[8]]).await;
    let (status, body) = put(
        &app,
        &format!("{COPA}/seeding"),
        &ana,
        json!({ "team_ids": teams }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = post_empty(&app, &format!("{COPA}/start"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // A semifinal do 1 contra o 4, decidida; P2 sai e o reserva P9 entra.
    let first = page(&app, &p[0], teams[0]).await;
    assert_eq!(first["situation"], "playing");
    assert_eq!(keys(&first), ["wb-1-1"]);
    let side = first["series"][0]["side"].as_str().unwrap().to_owned();
    let (status, body) = report(&app, &p[0], "wb-1-1", 1, game(&side, "awoken")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = confirm(&app, &p[6], "wb-1-1", 1).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = post(
        &app,
        &format!("{COPA}/teams/{}/substitution", teams[0]),
        &ana,
        json!({ "out": p[1].id, "in": p[8].id }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // O vencedor: na final, com P2 entre quem já jogou pelo time.
    let winner = page(&app, &p[3], teams[0]).await;
    assert_eq!(winner["situation"], "playing");
    assert_eq!(ids(&winner["team"]["members"]), [p[0].id, p[8].id]);
    assert_eq!(ids(&winner["former_players"]), [p[1].id]);
    assert_eq!(keys(&winner), ["wb-1-1", "wb-2-1"]);
    assert_eq!(winner["series"][0]["match"]["state"], "completed");
    // A outra semifinal ainda não foi jogada.
    assert_eq!(winner["series"][1]["match"]["state"], "pending");
    assert_eq!(winner["series"][0]["part_rounds"], 2);
    let opponents = ids_of(&winner["opponents"]);
    assert!(opponents.contains(&teams[3]), "{opponents:?}");

    // O perdedor: eliminado, entre o 3º e o 4º.
    let loser = page(&app, &p[0], teams[3]).await;
    assert_eq!(loser["situation"], "eliminated");
    assert_eq!(loser["placement"], json!({ "rank": 3, "tied": 2 }));
    assert_eq!(keys(&loser), ["wb-1-1"]);
    assert_eq!(ids(&loser["former_players"]), Vec::<i64>::new());
}

/// Os ids dos times de uma lista.
fn ids_of(list: &Value) -> Vec<i64> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_i64().unwrap())
        .collect()
}

#[tokio::test]
async fn the_duel_has_no_team_page() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    create_tournament(&app, &ana, copa(json!({}))).await;
    publish(&app, &ana, "copa").await;
    register(&app, "copa", &[&bia]).await;
    let team = team_ids(&app, &ana, "copa", &[&bia]).await[0];
    assert_eq!(
        get(&app, &format!("{COPA}/teams/{team}"), &ana).await,
        (StatusCode::NOT_FOUND, err("team.not_found"))
    );
}
