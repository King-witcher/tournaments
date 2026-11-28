//! Round robin: todas as partidas prontas no início, a tabela com os
//! desempates, o aviso da próxima partida de cada time, o fim com a
//! classificação e o pódio, e a desistência que vira W.O. em tudo que faltava.

use axum::{Router, http::StatusCode};
use serde_json::{Value, json};

use super::*;
use crate::common::*;
use crate::realtime::{clear, notices, outbox};

/// Os `match.ready` do outbox: `(destinatário, partida)`, em ordem.
async fn ready_notices(db: &sqlx::PgPool) -> Vec<(i64, String)> {
    notices(&outbox(db).await)
        .into_iter()
        .filter(|(code, ..)| code == "match.ready")
        .map(|(_, to, params)| (to[0], params["match"].as_str().unwrap().to_owned()))
        .collect()
}

async fn mine(app: &Router, who: &User) -> Value {
    let (status, body) = get(app, "/me/tournaments", who).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["registered"][0].clone()
}

/// Os `match.ready` do outbox em ordem de destinatário.
async fn sorted_notices(db: &sqlx::PgPool) -> Vec<(i64, String)> {
    let mut all = ready_notices(db).await;
    all.sort();
    all
}

/// Round robin de 4 em melhor de `best_of`, com P1 e P2 jogando a série deles,
/// que é da rodada 3: P1 enviou o mapa 1.
async fn p1_and_p2_playing(app: &Router, db: &sqlx::PgPool, ana: &User, best_of: u8) -> Vec<User> {
    let p = players(app, db, ana, 4).await;
    let body = copa(table("round_robin", json!({ "best_of": best_of })));
    start(app, ana, body, &[&p[0], &p[1], &p[2], &p[3]]).await;
    let (status, body) = report(app, &p[0], "rr-3-1", 1, game("a", MAPS[0])).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    p
}

#[tokio::test]
async fn the_next_series_waits_for_an_opponent_who_finishes_soon() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = p1_and_p2_playing(&app, &db, &ana, 3).await;

    // Quem está jogando fica na série dele, mesmo fora da ordem.
    assert_eq!(mine(&app, &p[0]).await["next_match"]["key"], "rr-3-1");
    let next = &mine(&app, &p[1]).await["next_match"];
    assert_eq!(
        (&next["key"], &next["task"]),
        (&json!("rr-3-1"), &json!("respond"))
    );

    // Na md3, com 1 x 0, falta só um mapa: P4 espera P1, sem sair da ordem.
    let next = &mine(&app, &p[3]).await["next_match"];
    assert_eq!(
        (&next["key"], &next["opponent_playing"]),
        (&json!("rr-1-1"), &json!(true))
    );
    let b = bracket(&app, &p[3]).await;
    assert_eq!(find(&b, "rr-3-1")["in_progress"], true);
    assert_eq!(find(&b, "rr-1-1")["in_progress"], false);
    assert_eq!(find(&b, "rr-1-1")["opponent_playing"], true);
    assert_eq!(find(&b, "rr-3-2")["opponent_playing"], false);
    // Quem não joga a série não vê a marca dela.
    let other = bracket(&app, &p[2]).await;
    assert_eq!(find(&other, "rr-1-1")["opponent_playing"], false);
}

#[tokio::test]
async fn the_next_series_jumps_when_the_opponent_takes_long() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = p1_and_p2_playing(&app, &db, &ana, 5).await;

    // Na md5, com 1 x 0, faltam dois mapas: P3 e P4, cujos adversários da vez
    // vão demorar, jogam entre si, fora da ordem.
    for who in [&p[2], &p[3]] {
        let next = &mine(&app, who).await["next_match"];
        assert_eq!(
            (&next["key"], &next["opponent_playing"]),
            (&json!("rr-3-2"), &json!(false))
        );
    }
}

#[tokio::test]
async fn the_bracket_gives_the_frags_of_each_decided_series_by_side() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    let body = copa(table("round_robin", json!({ "best_of": 3 })));
    start(&app, &ana, body, &[&p[0], &p[1], &p[2], &p[3]]).await;
    let frags = |m: &Value| (m["a_frags"].clone(), m["b_frags"].clone());
    let none = (Value::Null, Value::Null);

    // Antes da decisão, sem frags, mesmo com mapa confirmado.
    let (status, body) = report(&app, &p[0], "rr-1-1", 1, game("a", MAPS[0])).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = confirm(&app, &p[3], "rr-1-1", 1).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(frags(find(&bracket(&app, &p[0]).await, "rr-1-1")), none);

    // Decidida: 10 x 5 em cada mapa, cada soma no lado que a fez, seja qual
    // for o lado do vencedor.
    let (status, body) = report(&app, &p[0], "rr-1-1", 2, game("a", MAPS[1])).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = confirm(&app, &p[3], "rr-1-1", 2).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = report(&app, &p[2], "rr-1-2", 1, game("b", MAPS[0])).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = confirm(&app, &p[1], "rr-1-2", 1).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = report(&app, &p[2], "rr-1-2", 2, game("b", MAPS[1])).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = confirm(&app, &p[1], "rr-1-2", 2).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let b = bracket(&app, &p[0]).await;
    assert_eq!(frags(find(&b, "rr-1-1")), (json!(20), json!(10)));
    assert_eq!(frags(find(&b, "rr-1-2")), (json!(10), json!(20)));

    // Um mapa sem frags (série antiga) tira os frags da série inteira.
    sqlx::query("update match_games set a_frags = null, b_frags = null where number = 2")
        .execute(&db)
        .await
        .unwrap();
    let b = bracket(&app, &p[0]).await;
    assert_eq!(frags(find(&b, "rr-1-1")), none);
}

#[tokio::test]
async fn finishing_a_series_calls_the_free_opponent_too() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    let body = copa(table("round_robin", json!({ "best_of": 3 })));
    start(&app, &ana, body, &[&p[0], &p[1], &p[2], &p[3]]).await;
    favorite_wins(&app, &p, "rr-1-1", 2).await;
    clear(&db).await;

    // P2 e P3 terminam, e P1 e P4, que já sabiam da próxima, são chamados de
    // novo: era por eles que esperavam.
    favorite_wins(&app, &p, "rr-1-2", 2).await;
    assert_eq!(
        sorted_notices(&db).await,
        [
            (p[0].id, "rr-2-1".to_owned()),
            (p[1].id, "rr-2-2".to_owned()),
            (p[2].id, "rr-2-1".to_owned()),
            (p[3].id, "rr-2-2".to_owned()),
        ]
    );
}

#[tokio::test]
async fn whoever_is_already_playing_is_not_called() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    let body = copa(table("round_robin", json!({ "best_of": 3 })));
    start(&app, &ana, body, &[&p[0], &p[1], &p[2], &p[3]]).await;
    favorite_wins(&app, &p, "rr-1-1", 2).await;
    let (status, body) = report(&app, &p[0], "rr-2-1", 1, game("a", MAPS[0])).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    clear(&db).await;

    // P3 termina a série dele já jogando contra P1: não recebe aviso. P2 e P4
    // estão livres e são a vez um do outro.
    favorite_wins(&app, &p, "rr-1-2", 2).await;
    assert_eq!(
        sorted_notices(&db).await,
        [
            (p[1].id, "rr-2-2".to_owned()),
            (p[3].id, "rr-2-2".to_owned()),
        ]
    );

    // W.O. numa série que ninguém começou e não era a da vez: nada muda.
    clear(&db).await;
    let (status, body) = set_result(&app, &ana, "rr-3-2", walkover("a"), Some("ausente")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(sorted_notices(&db).await, []);
}

#[tokio::test]
async fn a_round_robin_plays_every_pair_and_ends_with_the_table() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    let body = copa(table("round_robin", json!({ "best_of": 1 })));
    start(&app, &ana, body, &[&p[0], &p[1], &p[2], &p[3]]).await;

    let b = bracket(&app, &p[0]).await;
    assert_eq!(
        b["format"],
        json!({ "format": "round_robin", "best_of": 1, "tiebreakers": ["head_to_head", "map_diff", "frag_diff"], "final_tie": "seed", "advance": null, "check_in": false })
    );
    assert_eq!(b["total_rounds"], 3);
    // Seis partidas, todas prontas, rodada 1 com 1 x 4 e 2 x 3.
    let ready = keys_in(&b, "ready");
    assert_eq!(ready.len(), 6);
    assert!(ready.iter().all(|k| k.starts_with("rr-")), "{ready:?}");
    assert_eq!(find(&b, "rr-1-1")["part"], "round_robin");
    assert_eq!(
        sides(&b, find(&b, "rr-1-1")),
        (json!(p[0].id), json!(p[3].id))
    );
    assert_eq!(
        sides(&b, find(&b, "rr-1-2")),
        (json!(p[1].id), json!(p[2].id))
    );
    assert_eq!(b["standings"], json!([]));
    assert_eq!(table_points(&b).iter().map(|r| r.1).sum::<i64>(), 0);
    assert_eq!(b["table"][0]["buchholz"], Value::Null);

    // Cada time recebe só a primeira partida dele, não as seis.
    assert_eq!(
        ready_notices(&db).await,
        [
            (p[0].id, "rr-1-1".to_owned()),
            (p[3].id, "rr-1-1".to_owned()),
            (p[1].id, "rr-1-2".to_owned()),
            (p[2].id, "rr-1-2".to_owned()),
        ]
    );
    // "Seus torneios": jogando, com a primeira partida.
    let first = mine(&app, &p[3]).await;
    assert_eq!(first["situation"], "playing");
    assert_eq!(first["next_match"]["key"], "rr-1-1");

    // Terminou uma série: os dois recebem a próxima deles (na rodada 2).
    clear(&db).await;
    favorite_wins(&app, &p, "rr-1-1", 1).await;
    let mut next = ready_notices(&db).await;
    next.sort();
    let to: Vec<i64> = next.iter().map(|n| n.0).collect();
    assert_eq!(to, [p[0].id, p[3].id]);
    assert!(next.iter().all(|n| n.1.starts_with("rr-2-")), "{next:?}");
    assert_eq!(mine(&app, &p[3]).await["next_match"]["key"], next[1].1);

    for key in keys_in(&bracket(&app, &p[0]).await, "ready") {
        favorite_wins(&app, &p, &key, 1).await;
    }
    let b = bracket(&app, &p[0]).await;
    assert_eq!(b["status"], "finished");
    assert_eq!(
        table_points(&b),
        [
            (json!(p[0].id), 3),
            (json!(p[1].id), 2),
            (json!(p[2].id), 1),
            (json!(p[3].id), 0)
        ]
    );
    let ahead: Vec<&Value> = (0..4).map(|i| &b["table"][i]["ahead_by"]).collect();
    assert_eq!(
        ahead,
        [
            &json!("series_diff"),
            &json!("series_diff"),
            &json!("series_diff"),
            &Value::Null
        ]
    );
    let first = table_row(&b, &p[0]);
    assert_eq!(
        (&first["wins"], &first["losses"], &first["map_diff"]),
        (&json!(3), &json!(0), &json!(3))
    );
    assert_eq!(
        standings(&b),
        json!([
            { "user_id": p[0].id, "rank": 1, "tied": 1 },
            { "user_id": p[1].id, "rank": 2, "tied": 1 },
            { "user_id": p[2].id, "rank": 3, "tied": 1 },
            { "user_id": p[3].id, "rank": 4, "tied": 1 },
        ])
    );
    let second = mine(&app, &p[1]).await;
    assert_eq!(
        (&second["situation"], &second["placement"]),
        (&json!("eliminated"), &json!({ "rank": 2, "tied": 1 }))
    );
    assert_eq!(mine(&app, &p[0]).await["situation"], "champion");
    // O pódio do aviso (Discord) sai da tabela.
    let events = outbox(&db).await;
    let finished = events
        .iter()
        .find(|e| e["announce"]["code"] == "tournament.finished")
        .unwrap();
    assert_eq!(
        finished["announce"]["params"]["podium"],
        json!([
            { "rank": 1, "player": "P1" },
            { "rank": 2, "player": "P2" },
            { "rank": 3, "player": "P3" },
        ])
    );
}

#[tokio::test]
async fn a_withdrawal_is_a_walkover_in_everything_left() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    let body = copa(table("round_robin", json!({ "best_of": 3 })));
    start(&app, &ana, body, &[&p[0], &p[1], &p[2], &p[3]]).await;
    favorite_wins(&app, &p, "rr-1-2", 2).await;

    let team = team_ids(&app, &ana, "copa", &[&p[3]]).await[0];
    let uri = format!("{COPA}/teams/{team}/withdrawal");
    let (status, body) = post_empty(&app, &uri, &ana).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    // As três partidas de P4 viram W.O., confirmadas pela desistência.
    let b = bracket(&app, &p[0]).await;
    let theirs: Vec<&Value> = b["matches"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| {
            [
                player(&b, &m["a"]["team_id"]),
                player(&b, &m["b"]["team_id"]),
            ]
            .contains(&json!(p[3].id))
        })
        .collect();
    assert_eq!(theirs.len(), 3);
    for m in theirs {
        assert_eq!(
            (
                &m["state"],
                &m["result"]["walkover"],
                &m["result"]["confirmed_via"]
            ),
            (&json!("completed"), &json!(true), &json!("withdrawal")),
            "{m}"
        );
    }
    // O W.O. vale vitória sem perder mapa (2 x 0 na md3), sem frags.
    let row = table_row(&b, &p[0]);
    assert_eq!(
        (
            &row["points"],
            &row["maps_won"],
            &row["maps_lost"],
            &row["frags_for"]
        ),
        (&json!(1), &json!(2), &json!(0), &json!(0))
    );
    assert_eq!(find(&b, "rr-1-1")["a_frags"], Value::Null);
    let out = table_row(&b, &p[3]);
    assert_eq!(
        (
            &out["points"],
            &out["played"],
            &out["losses"],
            &out["position"]
        ),
        (&json!(0), &json!(3), &json!(3), &json!(4))
    );

    for key in keys_in(&b, "ready") {
        favorite_wins(&app, &p, &key, 2).await;
    }
    let b = bracket(&app, &p[0]).await;
    assert_eq!(b["status"], "finished");
    assert_eq!(
        standings(&b)[3],
        json!({ "user_id": p[3].id, "rank": 4, "tied": 1 })
    );
    let gone = mine(&app, &p[3]).await;
    assert_eq!(
        (&gone["situation"], &gone["placement"]),
        (&json!("withdrawn"), &json!({ "rank": 4, "tied": 1 }))
    );
}

/// Round robin de 4 em md3: P2 vence P1 por 2 x 1, mas perde para P3; P1 vence
/// P3 e P4 por 2 x 0. P1 e P2 terminam com saldo +1, P1 com o saldo de mapas
/// melhor (+3 contra +1). Devolve os jogadores e a chave no fim.
async fn played_with(
    app: &Router,
    db: &sqlx::PgPool,
    ana: &User,
    tiebreakers: Value,
) -> (Vec<User>, Value) {
    let p = players(app, db, ana, 4).await;
    let body = copa(table(
        "round_robin",
        json!({ "best_of": 3, "tiebreakers": tiebreakers }),
    ));
    start(app, ana, body, &[&p[0], &p[1], &p[2], &p[3]]).await;
    let b = bracket(app, &p[0]).await;
    // (vencedor, perdedor, mapas do perdedor)
    for (winner, loser, lost) in [
        (1, 0, 1),
        (0, 2, 0),
        (0, 3, 0),
        (2, 1, 1),
        (1, 3, 1),
        (3, 2, 0),
    ] {
        let (w, l) = (json!(p[winner].id), json!(p[loser].id));
        let m = b["matches"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| {
                let s = sides(&b, m);
                s == (w.clone(), l.clone()) || s == (l.clone(), w.clone())
            })
            .unwrap();
        let key = m["key"].as_str().unwrap();
        let (a, other) = sides(&b, m);
        let user = |id: &Value| p.iter().find(|u| json!(u.id) == *id).unwrap();
        let (maps_a, maps_b) = if a == w { (2, lost) } else { (lost, 2) };
        play(app, user(&a), user(&other), key, maps_a, maps_b).await;
    }
    let b = bracket(app, &p[0]).await;
    assert_eq!(b["status"], "finished");
    (p, b)
}

#[tokio::test]
async fn the_table_follows_the_tiebreakers_of_the_stage() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    // Só o saldo de mapas: P1 fica à frente de P2, que venceu o confronto.
    let (p, b) = played_with(&app, &db, &ana, json!(["map_diff"])).await;
    assert_eq!(b["format"]["tiebreakers"], json!(["map_diff"]));
    let order: Vec<Value> = (0..4)
        .map(|i| player(&b, &b["table"][i]["team_id"]))
        .collect();
    let ahead: Vec<&Value> = (0..2).map(|i| &b["table"][i]["ahead_by"]).collect();
    assert_eq!(b["table"][0]["map_diff"], 3);
    assert_eq!(b["table"][1]["map_diff"], 1);
    assert_eq!(ahead, [&json!("map_diff"), &json!("series_diff")]);
    let ids = |i: [usize; 4]| i.map(|k| json!(p[k].id)).to_vec();
    assert_eq!(order, ids([0, 1, 3, 2]));
    assert_eq!(standings(&b)[0]["user_id"], p[0].id);
}

/// Round robin de 4 em md1 com draft de campeões, iniciado: as três séries de
/// P1 na ordem das rodadas, cada uma com o adversário (o índice em `p`) e o
/// lado de P1.
async fn draft_league(app: &Router, ana: &User, p: &[User]) -> Vec<(String, usize, &'static str)> {
    let rules = json!({
        "bans_per_series": 0, "mirror": true, "same_team": false, "no_repeat": null
    });
    let body = copa(with(
        table("round_robin", json!({ "best_of": 1 })),
        json!({ "veto": { "map_mode": "off", "champion_phase": true }, "champion_rules": rules }),
    ));
    start(app, ana, body, &[&p[0], &p[1], &p[2], &p[3]]).await;
    let b = bracket(app, &p[0]).await;
    let mut series = Vec::new();
    for key in keys_in(&b, "ready") {
        let (a, other) = sides(&b, find(&b, &key));
        let (opponent, side) = if a == json!(p[0].id) {
            (other, "a")
        } else if other == json!(p[0].id) {
            (a, "b")
        } else {
            continue;
        };
        let opponent = p.iter().position(|u| json!(u.id) == opponent).unwrap();
        series.push((key, opponent, side));
    }
    assert_eq!(series.len(), 3);
    series
}

fn veto_uri(key: &str, action: &str) -> String {
    format!("{COPA}/matches/{key}/veto/{action}")
}

/// Os códigos das não lidas de `who`.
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
async fn one_ready_per_team_and_none_while_playing() {
    let (db, _lease) = crate::db::test_db().await;
    let state = state(db.clone());
    let app = app_from(state.clone());
    let ana = user(&db, "Ana").await;
    create(&app, &ana, "quake-br").await;
    let p = players(&app, &db, &ana, 4).await;
    let series = draft_league(&app, &ana, &p).await;
    let [(first, x, first_side), (second, y, _), (third, ..)] = &series[..] else {
        unreachable!()
    };

    // A vez de P1 é a primeira: as outras não pedem nada agora.
    let b = bracket(&app, &p[0]).await;
    assert_eq!(find(&b, first)["turn_elsewhere"], false);
    assert_eq!(find(&b, second)["turn_elsewhere"], true);
    assert_eq!(find(&b, third)["turn_elsewhere"], true);
    let d = detail(&app, &p[0], second).await;
    assert_eq!(d["ready_elsewhere"], Value::Null);
    assert_eq!(d["playing_elsewhere"], Value::Null);

    // Pronto na primeira: a segunda diz onde ele está.
    let (status, body) = post_empty(&app, &veto_uri(first, "ready"), &p[0]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    api::realtime::dispatch_once(&state).await.unwrap();
    let opponent_ready = "match.opponent_ready".to_owned();
    assert!(unread(&app, &p[*x]).await.contains(&opponent_ready));
    let d = detail(&app, &p[0], second).await;
    assert_eq!(d["ready_elsewhere"]["key"], json!(first));
    assert_eq!(d["ready_elsewhere"]["opponent"]["captain"], json!(p[*x].id));

    // Pronto na segunda: sai da primeira, e o aviso ao adversário de lá vira
    // lido.
    let (status, body) = post_empty(&app, &veto_uri(second, "ready"), &p[0]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["ready_elsewhere"], Value::Null);
    let d = detail(&app, &p[0], first).await;
    assert_eq!(d["veto"][format!("ready_{first_side}")], false);
    assert!(!unread(&app, &p[*x]).await.contains(&opponent_ready));

    // O adversário marca: o veto começa, e P1 em jogo não marca a terceira.
    let (status, body) = post_empty(&app, &veto_uri(second, "ready"), &p[*y]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["veto"]["status"], "in_progress");
    let d = detail(&app, &p[0], third).await;
    assert_eq!(d["playing_elsewhere"]["key"], json!(second));
    assert_eq!(
        post_empty(&app, &veto_uri(third, "ready"), &p[0]).await,
        (StatusCode::CONFLICT, err("veto.team_playing"))
    );
}

#[tokio::test]
async fn a_forced_start_takes_the_ready_off_the_other_series() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    let series = draft_league(&app, &ana, &p).await;
    let [(first, _, side), (second, ..), _] = &series[..] else {
        unreachable!()
    };
    let (status, body) = post_empty(&app, &veto_uri(first, "ready"), &p[0]).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // A organização começa outra série de P1: ele não fica chamando a
    // primeira.
    let (status, body) = post_empty(&app, &veto_uri(second, "begin"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let d = detail(&app, &p[0], first).await;
    assert_eq!(d["veto"][format!("ready_{side}")], false);
    assert_eq!(d["ready_elsewhere"], Value::Null);
}
