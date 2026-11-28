//! Estatísticas da comunidade, do torneio e do membro, de uma final md3 com
//! veto de mapas jogada até o decisivo. A contagem em si (desfazer, picks de
//! campeão que não foram jogados, placares) tem os testes de `tally`.

use axum::{Router, http::StatusCode};
use serde_json::{Value, json};

use crate::common::*;
use crate::matches::{COPA, confirm, copa, game, players, report, single, start};

const STATS: &str = "/tenants/quake-br/statistics";

async fn ok(app: &Router, uri: &str, who: &User) -> Value {
    let (status, body) = get(app, uri, who).await;
    assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    body
}

/// O mapa `slug` da lista `maps`.
fn map<'a>(maps: &'a Value, slug: &str) -> &'a Value {
    maps.as_array()
        .unwrap()
        .iter()
        .find(|m| m["slug"] == slug)
        .unwrap_or_else(|| panic!("{slug} fora de {maps}"))
}

#[tokio::test]
async fn a_vetoed_final_counts_bans_picks_and_the_decider() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    // Sem torneio iniciado, nenhuma modalidade.
    let empty = ok(&app, STATS, &bia).await;
    assert_eq!(
        (&empty["team_sizes"], &empty["team_size"]),
        (&json!([]), &json!(null))
    );

    let p = players(&app, &db, &ana, 2).await;
    let veto = json!({ "map_mode": "veto", "champion_phase": false, "order": "bans_first" });
    start(
        &app,
        &ana,
        copa(with(single(3, 3), json!({ "veto": veto }))),
        &[&p[0], &p[1]],
    )
    .await;
    let veto_uri = format!("{COPA}/matches/wb-1-1/veto");
    for who in [&p[0], &p[1]] {
        let (status, body) = post_empty(&app, &format!("{veto_uri}/ready"), who).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    for (who, slug) in [
        (&p[0], "awoken"),
        (&p[1], "blood-covenant"),
        (&p[0], "corrupted-keep"),
        (&p[1], "molten-falls"),
        (&p[0], "vale-of-pnath"),
        (&p[1], "ruins-of-sarnath"),
    ] {
        let (status, body) = post(
            &app,
            &format!("{veto_uri}/steps"),
            who,
            json!({ "map": slug }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{slug}: {body}");
    }
    // Cada um vence o mapa que escolheu; P1 (a) vence o decisivo: 2–1.
    for (n, side, slug) in [
        (1, "a", "vale-of-pnath"),
        (2, "b", "ruins-of-sarnath"),
        (3, "a", "deep-embrace"),
    ] {
        let (reporter, opponent) = if side == "a" {
            (&p[0], &p[1])
        } else {
            (&p[1], &p[0])
        };
        let (status, body) = report(&app, reporter, "wb-1-1", n, game(side, slug)).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let (status, body) = confirm(&app, opponent, "wb-1-1", n).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }

    let tenant = ok(&app, STATS, &bia).await;
    assert_eq!(
        (&tenant["team_sizes"], &tenant["team_size"]),
        (&json!([1]), &json!(1))
    );
    let s = &tenant["statistics"];
    let summary = &s["summary"];
    assert_eq!(
        (
            &summary["series"],
            &summary["games"],
            &summary["walkovers"],
            &summary["map_veto_series"]
        ),
        (&json!(1), &json!(3), &json!(0), &json!(1))
    );
    assert_eq!(summary["full_length"], json!({ "count": 1, "of": 1 }));
    assert_eq!(summary["comebacks"], json!({ "count": 0, "of": 1 }));
    assert_eq!(
        summary["scores"],
        json!([{ "winner": 2, "loser": 1, "count": 1 }])
    );
    let vale = map(&s["maps"], "vale-of-pnath");
    assert_eq!(
        (
            &vale["played"],
            &vale["picked"],
            &vale["picker_games"],
            &vale["picker_wins"]
        ),
        (&json!(1), &json!(1), &json!(1), &json!(1))
    );
    assert_eq!(vale["avg_frags"], json!(15.0));
    assert_eq!(map(&s["maps"], "deep-embrace")["deciders"], 1);
    let awoken = map(&s["maps"], "awoken");
    assert_eq!(
        (&awoken["banned"], &awoken["veto_series"]),
        (&json!(1), &json!(1))
    );
    assert_eq!(s["champions"], json!([]));
    // Pedir uma modalidade sem torneio cai na que tem.
    assert_eq!(
        ok(&app, &format!("{STATS}?team_size=3"), &bia).await["team_size"],
        1
    );

    // O torneio, com o detalhe de P1: os bans dele e os que sofreu.
    let team = team_ids(&app, &ana, "copa", &[&p[0]]).await[0];
    let t = ok(&app, &format!("{COPA}/statistics?team={team}"), &bia).await;
    assert_eq!(t["stages"], json!([1]));
    assert_eq!(t["statistics"]["summary"], *summary);
    assert_eq!(t["teams"].as_array().unwrap().len(), 2);
    let mine = &t["team"]["maps"];
    assert_eq!(map(mine, "corrupted-keep")["banned"], 1);
    assert_eq!(map(mine, "molten-falls")["banned_against"], 1);
    let deep = map(mine, "deep-embrace");
    assert_eq!(
        (&deep["played"], &deep["wins"], &deep["picked"]),
        (&json!(1), &json!(1), &json!(0))
    );
    // Fase sem jogo: zero, e o time fora dela não tem detalhe de outro torneio.
    let other = ok(
        &app,
        &format!("{COPA}/statistics?stage=2&team=999999"),
        &bia,
    )
    .await;
    assert_eq!(other["statistics"]["summary"]["games"], 0);
    assert!(other["team"].is_null());

    // O membro: os mesmos números de P1, pela escalação.
    let m = ok(
        &app,
        &format!("/tenants/quake-br/members/{}/statistics", p[0].id),
        &bia,
    )
    .await;
    assert_eq!(m["team_size"], 1);
    assert_eq!(m["statistics"]["maps"], *mine);
    // E a evolução do rating diz o torneio de cada mapa.
    let r = ok(
        &app,
        &format!("/tenants/quake-br/ratings/{}", p[0].id),
        &bia,
    )
    .await;
    assert_eq!(r["history"][0]["tournament"], "copa");
}

#[tokio::test]
async fn a_draft_tournament_has_no_statistics_for_players() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    create_tournament(&app, &ana, copa(json!({}))).await;
    let (status, body) = get(&app, &format!("{COPA}/statistics"), &bia).await;
    assert_eq!(
        (status, body),
        (StatusCode::NOT_FOUND, err("tournament.not_found"))
    );
    ok(&app, &format!("{COPA}/statistics"), &ana).await;
}
