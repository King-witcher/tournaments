//! O que a organização faz nas séries (lançar, confirmar, corrigir, anular,
//! W.O., desfazer o veto, tirar o screenshot de alguém) e nas fases (check-in,
//! início, desfazer, empate decidido). O que o jogador faz na mesma série não
//! entra.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use super::{actor, all, codes, log, one};
use crate::common::*;
use crate::matches::{
    COPA, MAPS, bracket, confirm, contest, copa, game, players, report, set_game, set_result,
    sides, single, start, table, walkover,
};
use crate::screenshots::{FINAL, attach_screenshot, cup, screenshots_uri};
use crate::stages::{linked, play_out};

/// Os eventos de série (`match.*`), do mais novo ao mais antigo.
fn of_matches(items: &[Value]) -> Vec<&Value> {
    items
        .iter()
        .filter(|i| i["action"].as_str().unwrap().starts_with("match."))
        .collect()
}

#[tokio::test]
async fn what_the_organization_does_in_a_series() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 2).await;
    start(&app, &ana, copa(single(3, 3)), &[&p[0], &p[1]]).await;
    let k = "wb-1-1";
    // Os jogadores enviam e confirmam o 1; o 2, enviado, a organização anula.
    let (status, body) = report(&app, &p[0], k, 1, game("a", MAPS[0])).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(confirm(&app, &p[1], k, 1).await.0, StatusCode::OK);
    assert_eq!(
        report(&app, &p[0], k, 2, game("a", MAPS[1])).await.0,
        StatusCode::OK
    );
    let replay = format!("{COPA}/matches/{k}/games/2/replay");
    let note = json!({ "comment": "Queda do servidor" });
    let (status, body) = post(&app, &replay, &ana, note).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // De novo; contestado, a organização confirma como veio (a série fecha) e
    // depois corrige (reabre).
    assert_eq!(
        report(&app, &p[0], k, 2, game("a", MAPS[1])).await.0,
        StatusCode::OK
    );
    assert_eq!(contest(&app, &p[1], k, 2, "Errado").await.0, StatusCode::OK);
    assert_eq!(confirm(&app, &ana, k, 2).await.0, StatusCode::OK);
    let (status, body) = set_game(&app, &ana, k, 2, game("b", MAPS[1]), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = set_game(&app, &ana, k, 3, game("a", MAPS[2]), Some("Lançado")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = set_result(&app, &ana, k, walkover("b"), Some("Não apareceu")).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let items = log(&app, &ana, "copa").await;
    let series = of_matches(&items);
    let seen: Vec<&str> = series
        .iter()
        .map(|i| i["action"].as_str().unwrap())
        .collect();
    assert_eq!(
        seen,
        [
            "match.result_set",
            "match.game_entered",
            "match.game_corrected",
            "match.game_entered",
            "match.game_replayed",
        ]
    );
    for item in &series {
        assert_eq!(actor(item), ana.id);
        assert_eq!(
            item["target"],
            json!({ "type": "match", "id": null, "label": k, "name": null })
        );
        assert_eq!(item["details"]["match_key"], k);
    }
    assert_eq!(
        series[0]["details"],
        json!({ "match_key": k, "kind": "walkover", "comment": "Não apareceu" })
    );
    assert_eq!(
        series[0]["changes"],
        json!({ "result": {
            "from": { "winner": "a", "score": [2, 1] },
            "to": { "winner": "b", "score": null },
        } })
    );
    assert_eq!(
        (&series[1]["details"], &series[1]["changes"]),
        (
            &json!({ "match_key": k, "game": 3, "comment": "Lançado" }),
            &json!({
                "map": { "from": null, "to": MAPS[2] },
                "a_frags": { "from": null, "to": 10 },
                "b_frags": { "from": null, "to": 5 },
            })
        )
    );
    assert_eq!(
        (&series[2]["details"], &series[2]["changes"]),
        (
            &json!({ "match_key": k, "game": 2 }),
            &json!({
                "a_frags": { "from": 10, "to": 5 },
                "b_frags": { "from": 5, "to": 10 },
            })
        )
    );
    let result = json!({ "map": MAPS[1], "a_frags": 10, "b_frags": 5 });
    assert_eq!(
        series[3]["details"],
        json!({ "match_key": k, "game": 2, "confirmed": true, "contested": true, "result": result })
    );
    assert_eq!(
        series[4]["details"],
        json!({ "match_key": k, "game": 2, "comment": "Queda do servidor", "result": result })
    );
}

#[tokio::test]
async fn the_organization_undoes_a_veto_step() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 2).await;
    let veto = json!({ "veto": { "map_mode": "veto", "champion_phase": false } });
    start(&app, &ana, copa(with(single(3, 3), veto)), &[&p[0], &p[1]]).await;
    let uri = |action: &str| format!("{COPA}/matches/wb-1-1/veto/{action}");
    for who in [&p[0], &p[1]] {
        assert_eq!(post_empty(&app, &uri("ready"), who).await.0, StatusCode::OK);
    }
    let (status, d) = post(&app, &uri("steps"), &p[0], json!({ "map": MAPS[0] })).await;
    assert_eq!(status, StatusCode::OK, "{d}");
    let (status, d) = post_empty(&app, &uri("undo"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{d}");

    let items = log(&app, &ana, "copa").await;
    // O "Pronto" e o passo dos jogadores não entram.
    let undone = one(&items, "match.veto_undone");
    assert_eq!(of_matches(&items).len(), 1);
    assert_eq!(actor(undone), ana.id);
    assert_eq!(
        undone["details"],
        json!({ "match_key": "wb-1-1", "game": 1 })
    );
}

#[tokio::test]
async fn the_organization_removes_someone_elses_screenshot() {
    let (db, _lease) = crate::db::test_db().await;
    let c = cup(&db, 3, json!({})).await;
    let (_, mine) = attach_screenshot(&c.app, &c.p1, FINAL, 1).await;
    let (_, theirs) = attach_screenshot(&c.app, &c.p2, FINAL, 1).await;
    let uri = |s: &Value| format!("{}/{}", screenshots_uri(FINAL, 1), s["id"]);
    // O próprio, pelo jogador, não entra.
    assert_eq!(
        delete(&c.app, &uri(&mine), &c.p1).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        delete(&c.app, &uri(&theirs), &c.ana).await.0,
        StatusCode::NO_CONTENT
    );

    let items = log(&c.app, &c.ana, "copa").await;
    let removed = one(&items, "match.screenshot_removed");
    assert_eq!(of_matches(&items).len(), 1);
    assert_eq!(actor(removed), c.ana.id);
    assert_eq!(
        removed["details"],
        json!({ "match_key": FINAL, "game": 1, "uploaded_by": c.p2.id })
    );
}

#[tokio::test]
async fn the_organization_decides_the_tie() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 3).await;
    let rr = json!({ "best_of": 1, "tiebreakers": [], "final_tie": "organizer" });
    start(
        &app,
        &ana,
        copa(table("round_robin", rr)),
        &[&p[0], &p[1], &p[2]],
    )
    .await;
    // Cada um vence um: os três empatam.
    for (winner, loser) in [(0, 1), (1, 2), (2, 0)] {
        let b = bracket(&app, &ana).await;
        let m = b["matches"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| {
                let (a, x) = sides(&b, m);
                let pair = [json!(p[winner].id), json!(p[loser].id)];
                pair.contains(&a) && pair.contains(&x)
            })
            .unwrap();
        let side = if sides(&b, m).0 == p[winner].id {
            "a"
        } else {
            "b"
        };
        let key = m["key"].as_str().unwrap();
        let (status, body) = set_result(&app, &ana, key, walkover(side), None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let b = bracket(&app, &ana).await;
    let teams = b["pending_ties"][0]["team_ids"].clone();
    let decision = json!({ "teams": teams, "reason": "Melhor de 3 na live" });
    let (status, body) = post(&app, &format!("{COPA}/ties"), &ana, decision).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let items = log(&app, &ana, "copa").await;
    assert_eq!(all(&items, "match.result_set").len(), 3);
    let tie = one(&items, "stage.tie_decided");
    assert_eq!(actor(tie), ana.id);
    assert_eq!(
        tie["details"],
        json!({ "stage": 1, "teams": teams, "reason": "Melhor de 3 na live" })
    );
    assert_eq!(tie["target"], Value::Null);
}

#[tokio::test]
async fn the_next_stage_check_in_start_and_undo() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    let all_four: Vec<&User> = p.iter().collect();
    start(
        &app,
        &ana,
        linked(json!({ "advance": 4, "check_in": true })),
        &all_four,
    )
    .await;
    play_out(&app, &p).await;
    let stage = format!("{COPA}/stages/2");
    let (status, body) = post_empty(&app, &format!("{stage}/check-in/open"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let teams = team_ids(&app, &ana, "copa", &all_four).await;
    let check_in = |team: i64| format!("{stage}/teams/{team}/check-in");
    // A organização confirma pelo time de P1 (e desfaz e confirma de novo);
    // os outros, cada um pelo próprio, sem registro.
    for method in [Method::POST, Method::DELETE, Method::POST] {
        let (status, body) = call(&app, method, &check_in(teams[0]), Some(&ana), None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    for (team, who) in teams[1..].iter().zip(&p[1..]) {
        let (status, body) = post_empty(&app, &check_in(*team), who).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let (status, body) = post_empty(&app, &format!("{stage}/start"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = delete(&app, &format!("{stage}/start"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let items = log(&app, &ana, "copa").await;
    assert_eq!(
        codes(&items)[..6],
        [
            "stage.start_undone",
            "stage.started",
            "participant.checked_in",
            "participant.check_in_undone",
            "participant.checked_in",
            "stage.check_in_opened",
        ]
    );
    for item in &items[..6] {
        assert_eq!(actor(item), ana.id);
        assert_eq!(item["details"], json!({ "stage": 2 }), "{item}");
    }
    // No duelo, o time da fase é o jogador.
    assert_eq!(
        (&items[2]["target"]["type"], &items[2]["target"]["id"]),
        (&json!("user"), &json!(p[0].id))
    );
}
