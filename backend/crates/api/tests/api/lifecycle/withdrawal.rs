//! Desistência do time num torneio em andamento (marcada pelo organizador,
//! pelo capitão ou porque o jogador saiu da comunidade; no duelo, o time é de
//! um jogador) e o W.O. automático nas partidas prontas com quem desistiu,
//! agora e depois.

use axum::{Router, http::StatusCode};
use serde_json::{Value, json};

use crate::common::*;
use crate::matches::{
    COPA, age, bracket, copa, find, game, kinds, play, players, report, single, start,
};
use crate::realtime::{clear, ids, notices, outbox};

/// O organizador `by` marca a desistência do time `team`.
async fn withdraw_team(app: &Router, by: &User, team: i64) -> (StatusCode, Value) {
    let uri = format!("{COPA}/teams/{team}/withdrawal");
    post_empty(app, &uri, by).await
}

/// O organizador `by` marca a desistência do time de `who` (no duelo, o dele).
async fn withdraw(app: &Router, by: &User, who: &User) -> (StatusCode, Value) {
    let team = team_ids(app, by, "copa", &[who]).await[0];
    withdraw_team(app, by, team).await
}

async fn ok(app: &Router, by: &User, who: &User) {
    let (status, body) = withdraw(app, by, who).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
}

async fn detail(app: &Router, who: &User, key: &str) -> Value {
    let (status, body) = get(app, &format!("{COPA}/matches/{key}"), who).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

/// O inscrito `who` na lista de inscritos.
async fn participant(app: &Router, viewer: &User, who: &User) -> Value {
    let (_, list) = get(app, &format!("{COPA}/participants"), viewer).await;
    list.as_array()
        .unwrap()
        .iter()
        .find(|p| p["user_id"] == who.id)
        .cloned()
        .unwrap()
}

/// O W.O. automático de `key`: o histórico e o vencedor (`user_id` do jogador
/// do time).
async fn auto_walkover(app: &Router, viewer: &User, key: &str) -> (Vec<String>, Value) {
    let d = detail(app, viewer, key).await;
    let result = &d["summary"]["result"];
    assert_eq!(
        (&result["walkover"], &result["confirmed_via"]),
        (&json!(true), &json!("withdrawal")),
        "{key}: {d}"
    );
    let last = d["history"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(last["actor"], Value::Null, "{key}");
    let history = kinds(&d);
    let winner = &last["outcome"]["winner"];
    assert_eq!(winner["members"].as_array().unwrap().len(), 1, "{key}");
    (history, winner["members"][0]["user_id"].clone())
}

#[tokio::test]
async fn the_organizer_marks_a_withdrawal_and_the_ready_match_is_a_walkover() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    start(
        &app,
        &ana,
        copa(single(3, 3)),
        &[&p[0], &p[1], &p[2], &p[3]],
    )
    .await;

    assert_eq!(
        withdraw(&app, &p[0], &p[3]).await,
        (StatusCode::FORBIDDEN, err("tenant.forbidden"))
    );
    ok(&app, &ana, &p[3]).await;
    // De novo não muda nada.
    ok(&app, &ana, &p[3]).await;

    let (history, winner) = auto_walkover(&app, &ana, "wb-1-1").await;
    assert_eq!(
        (history, winner),
        (vec!["auto_walkover".to_owned()], json!(p[0].id))
    );
    // Desistiu do torneio, mas continua na comunidade e na chave.
    let mine = participant(&app, &ana, &p[3]).await;
    assert_eq!(
        (&mine["withdrawn"], &mine["left"]),
        (&json!(true), &json!(false))
    );
    assert_eq!(
        get(&app, "/tenants/quake-br", &p[3]).await.0,
        StatusCode::OK
    );
    let b = bracket(&app, &p[3]).await;
    let entrant = b["entrants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["members"][0]["user_id"] == p[3].id);
    assert_eq!(entrant.unwrap()["withdrawn"], true);

    // O resto segue normal.
    play(&app, &p[1], &p[2], "wb-1-2", 2, 0).await;
    let b = bracket(&app, &ana).await;
    assert_eq!(find(&b, "wb-2-1")["state"], "ready");
}

#[tokio::test]
async fn a_pending_report_gives_way_to_the_walkover() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    start(
        &app,
        &ana,
        copa(single(3, 3)),
        &[&p[0], &p[1], &p[2], &p[3]],
    )
    .await;
    // Um mapa confirmado e outro pendente.
    let (status, _) = report(&app, &p[0], "wb-1-1", 1, game("a", "awoken")).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = report(&app, &p[3], "wb-1-1", 1, game("a", "awoken")).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = post_empty(
        &app,
        &format!("{COPA}/matches/wb-1-1/games/1/confirm"),
        &p[3],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = report(&app, &p[3], "wb-1-1", 2, game("b", "vestibule-of-exile")).await;
    assert_eq!(status, StatusCode::OK);

    ok(&app, &ana, &p[0]).await;
    let (history, winner) = auto_walkover(&app, &ana, "wb-1-1").await;
    assert_eq!(
        history,
        [
            "reported:1",
            "confirmed:1",
            "reported:2",
            "voided:2",
            "auto_walkover"
        ]
    );
    assert_eq!(winner, p[3].id);
    // O mapa jogado fica.
    let d = detail(&app, &ana, "wb-1-1").await;
    assert_eq!(d["games"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn leaving_mid_tournament_walks_over_now_and_later() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    // Eliminação dupla: quem perde na chave de cima cai na de baixo.
    start(&app, &ana, copa(json!({})), &[&p[0], &p[1], &p[2], &p[3]]).await;

    let (status, body) = delete(&app, "/tenants/quake-br/me", &p[3]).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let (_, winner) = auto_walkover(&app, &ana, "wb-1-1").await;
    assert_eq!(winner, p[0].id);
    let mine = participant(&app, &ana, &p[3]).await;
    assert_eq!(
        (&mine["withdrawn"], &mine["left"]),
        (&json!(true), &json!(true))
    );
    // Na chave de baixo ele espera o perdedor de wb-1-2.
    assert_eq!(
        find(&bracket(&app, &ana).await, "lb-1-1")["state"],
        "pending"
    );

    // Quando a partida fica pronta, vira W.O. também.
    play(&app, &p[1], &p[2], "wb-1-2", 2, 1).await;
    let (history, winner) = auto_walkover(&app, &ana, "lb-1-1").await;
    assert_eq!(
        (history, winner),
        (vec!["auto_walkover".to_owned()], json!(p[2].id))
    );
    let b = bracket(&app, &ana).await;
    assert_eq!(find(&b, "wb-2-1")["state"], "ready");
    assert_eq!(b["status"], "in_progress");
}

#[tokio::test]
async fn with_both_sides_out_the_better_seed_advances() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    start(&app, &ana, copa(json!({})), &[&p[0], &p[1], &p[2], &p[3]]).await;

    ok(&app, &ana, &p[3]).await;
    ok(&app, &ana, &p[2]).await;
    // P4 e P3 caem na chave de baixo, os dois fora: avança o seed 3.
    let (_, winner) = auto_walkover(&app, &ana, "lb-1-1").await;
    assert_eq!(winner, p[2].id);
    // Na próxima, ele leva W.O. de quem perder a final da chave de cima.
    play(&app, &p[0], &p[1], "wb-2-1", 2, 0).await;
    let (_, winner) = auto_walkover(&app, &ana, "lb-2-1").await;
    assert_eq!(winner, p[1].id);
}

#[tokio::test]
async fn walkovers_follow_confirmations_by_deadline() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    start(
        &app,
        &ana,
        copa(single(3, 3)),
        &[&p[0], &p[1], &p[2], &p[3]],
    )
    .await;
    play(&app, &p[0], &p[3], "wb-1-1", 2, 0).await;
    // P1 desiste já classificado para a final, que ainda espera wb-1-2.
    ok(&app, &ana, &p[0]).await;
    assert_eq!(
        find(&bracket(&app, &ana).await, "wb-2-1")["state"],
        "pending"
    );

    for (n, map) in [(1, "awoken"), (2, "vestibule-of-exile")] {
        let (status, _) = report(&app, &p[1], "wb-1-2", n, game("a", map)).await;
        assert_eq!(status, StatusCode::OK);
    }
    age(&db, 60).await;

    // Ler a chave confirma os mapas pelo tempo, a série fecha e a final vira
    // W.O.: acabou.
    let b = bracket(&app, &ana).await;
    assert_eq!(find(&b, "wb-1-2")["result"]["confirmed_via"], "maps");
    assert_eq!(b["status"], "finished");
    let (_, winner) = auto_walkover(&app, &ana, "wb-2-1").await;
    assert_eq!(winner, p[1].id);
    let champion = team_ids(&app, &ana, "copa", &[&p[1]]).await[0];
    assert_eq!(b["standings"][0]["team_id"], champion);
}

#[tokio::test]
async fn only_bracket_entrants_of_tournaments_in_progress_withdraw() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 3).await;
    // Com check-in: P3 se inscreve e não faz, fica fora da chave.
    create_tournament(&app, &ana, duel("copa")).await;
    publish(&app, &ana, "copa").await;
    register(&app, "copa", &[&p[0], &p[1], &p[2]]).await;
    assert_eq!(
        withdraw(&app, &ana, &p[0]).await,
        (StatusCode::CONFLICT, err("tournament.not_in_progress"))
    );
    let (status, _) = post_empty(&app, &format!("{COPA}/check-in/open"), &ana).await;
    assert_eq!(status, StatusCode::OK);
    for who in [&p[0], &p[1]] {
        let (status, _) = post_empty(&app, &format!("{COPA}/check-in"), who).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }
    let (status, _) = post_empty(&app, &format!("{COPA}/start"), &ana).await;
    assert_eq!(status, StatusCode::OK);

    assert_eq!(
        withdraw(&app, &ana, &p[2]).await,
        (StatusCode::CONFLICT, err("team.not_in_bracket"))
    );
    // Time que não é do torneio.
    assert_eq!(
        withdraw_team(&app, &ana, 999_999).await,
        (StatusCode::NOT_FOUND, err("team.not_found"))
    );
    let missing = "/tenants/quake-br/tournaments/nada/teams/1/withdrawal";
    assert_eq!(
        post_empty(&app, missing, &ana).await,
        (StatusCode::NOT_FOUND, err("tournament.not_found"))
    );

    // Com dois na chave, os W.O. levam o torneio até o fim.
    ok(&app, &ana, &p[1]).await;
    let b = bracket(&app, &ana).await;
    assert_eq!(b["status"], "finished");
    assert_eq!(
        withdraw(&app, &ana, &p[0]).await,
        (StatusCode::CONFLICT, err("tournament.not_in_progress"))
    );
}

#[tokio::test]
async fn undoing_the_start_drops_the_withdrawn() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 3).await;
    start(&app, &ana, copa(single(3, 3)), &[&p[0], &p[1], &p[2]]).await;
    ok(&app, &ana, &p[2]).await;

    let (status, body) = delete(&app, &format!("{COPA}/start"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (_, list) = get(&app, &format!("{COPA}/participants"), &ana).await;
    let ids: Vec<_> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["user_id"].clone())
        .collect();
    assert_eq!(ids, [json!(p[0].id), json!(p[1].id)]);
    let (status, body) = post_empty(&app, &format!("{COPA}/start"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, list) = get(&app, &format!("{COPA}/participants"), &ana).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        list.as_array()
            .unwrap()
            .iter()
            .all(|p| p["withdrawn"] == false)
    );
}

/// `who` desiste do torneio pelo site (no TDM, o capitão pelo time).
async fn give_up(app: &Router, who: &User) -> (StatusCode, Value) {
    post_empty(app, &format!("{COPA}/withdrawal"), who).await
}

/// Os avisos de desistência no outbox: código, quem recebe e parâmetros.
async fn withdrawal_notices(db: &sqlx::PgPool) -> Vec<(String, Vec<i64>, Value)> {
    notices(&outbox(db).await)
        .into_iter()
        .filter(|(code, ..)| code.ends_with("_withdrew"))
        .collect()
}

#[tokio::test]
async fn a_player_withdraws_and_the_organizers_are_told() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let olga = organizer(&app, &db, &ana, "Olga").await;
    let outsider = member(&app, &db, &ana, "Fora").await;
    let p = players(&app, &db, &ana, 4).await;
    start(
        &app,
        &ana,
        copa(single(3, 3)),
        &[&p[0], &p[1], &p[2], &p[3]],
    )
    .await;

    assert_eq!(
        give_up(&app, &outsider).await,
        (StatusCode::CONFLICT, err("participant.not_registered"))
    );
    // Eliminado, já não tem o que deixar.
    play(&app, &p[0], &p[3], "wb-1-1", 2, 0).await;
    assert_eq!(
        give_up(&app, &p[3]).await,
        (StatusCode::CONFLICT, err("participant.not_playing"))
    );

    clear(&db).await;
    let (status, body) = give_up(&app, &p[1]).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let (_, winner) = auto_walkover(&app, &ana, "wb-1-2").await;
    assert_eq!(winner, p[2].id);
    assert_eq!(participant(&app, &ana, &p[1]).await["withdrawn"], true);
    assert_eq!(
        withdrawal_notices(&db).await,
        [(
            "tournament.player_withdrew".to_owned(),
            ids(&[&ana, &olga]),
            json!({ "tournament": "Copa de Outubro", "player": "P2" })
        )]
    );
    let event = outbox(&db)
        .await
        .into_iter()
        .find(|e| e["notice"]["code"] == "tournament.player_withdrew")
        .unwrap();
    assert_eq!(event["notice"]["path"], "/quake-br/copa/bracket");
    assert_eq!(
        give_up(&app, &p[1]).await,
        (StatusCode::CONFLICT, err("team.withdrawn"))
    );
}

#[tokio::test]
async fn in_tdm_only_the_captain_withdraws_the_whole_team() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    let who: Vec<&User> = p.iter().collect();
    // P1 e P3 são os capitães.
    crate::teams::started(&app, &ana, crate::teams::tdm(2, json!({})), 2, &who).await;
    clear(&db).await;

    assert_eq!(
        give_up(&app, &p[1]).await,
        (StatusCode::FORBIDDEN, err("team.withdrawal_not_captain"))
    );
    let (status, body) = give_up(&app, &p[0]).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    assert_eq!(
        withdrawal_notices(&db).await,
        [(
            "tournament.team_withdrew".to_owned(),
            ids(&[&ana]),
            json!({ "tournament": "Copa de Outubro", "team": "P1", "captain": "P1" })
        )]
    );
    // A única série vira W.O. e o torneio acaba.
    assert_eq!(bracket(&app, &ana).await["status"], "finished");
    assert_eq!(
        give_up(&app, &p[2]).await,
        (StatusCode::CONFLICT, err("tournament.not_in_progress"))
    );
}
