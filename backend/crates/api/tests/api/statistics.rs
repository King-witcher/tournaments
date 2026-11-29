//! Estatísticas da comunidade, do torneio e do membro, com os filtros: uma
//! final md3 com veto de mapas jogada até o decisivo, e um draft de campeões.
//! A contagem em si (desfazer, espelho, série par, correção, TDM, destaques)
//! tem os testes de `tally`.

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

/// O item `slug` da lista `list`.
fn item<'a>(list: &'a Value, slug: &str) -> &'a Value {
    list.as_array()
        .unwrap()
        .iter()
        .find(|m| m["slug"] == slug)
        .unwrap_or_else(|| panic!("{slug} fora de {list}"))
}

fn slugs(list: &Value) -> Vec<&str> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|m| m["slug"].as_str().unwrap())
        .collect()
}

/// A final md3 entre P1 (a) e P2: P1 bane awoken, P2 bane blood-covenant,
/// P1 bane corrupted-keep, P2 bane molten-falls, P1 escolhe vale-of-pnath, P2
/// escolhe ruins-of-sarnath; cada um vence o que escolheu e P1 vence o
/// decisivo, deep-embrace: 2–1, todos os mapas 10–5.
async fn vetoed_final(app: &Router, db: &sqlx::PgPool, ana: &User) -> Vec<User> {
    let p = players(app, db, ana, 2).await;
    let veto = json!({ "map_mode": "veto", "champion_phase": false, "order": "bans_first" });
    start(
        app,
        ana,
        copa(with(single(3, 3), json!({ "veto": veto }))),
        &[&p[0], &p[1]],
    )
    .await;
    let veto_uri = format!("{COPA}/matches/wb-1-1/veto");
    for who in [&p[0], &p[1]] {
        let (status, body) = post_empty(app, &format!("{veto_uri}/ready"), who).await;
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
            app,
            &format!("{veto_uri}/steps"),
            who,
            json!({ "map": slug }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{slug}: {body}");
    }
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
        let (status, body) = report(app, reporter, "wb-1-1", n, game(side, slug)).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let (status, body) = confirm(app, opponent, "wb-1-1", n).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    p
}

#[tokio::test]
async fn the_community_counts_the_veto_and_combines_the_filters() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    // Sem torneio iniciado, nenhuma modalidade.
    let empty = ok(&app, STATS, &bia).await;
    assert_eq!(
        (
            &empty["options"]["team_sizes"],
            &empty["filters"]["team_size"]
        ),
        (&json!([]), &json!(null))
    );
    let p = vetoed_final(&app, &db, &ana).await;

    let tenant = ok(&app, STATS, &bia).await;
    let options = &tenant["options"];
    assert_eq!(options["team_sizes"], json!([1]));
    assert_eq!(
        options["players"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x["nickname"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["P1", "P2"]
    );
    // As arenas jogadas ou vetadas, por nome.
    assert_eq!(options["maps"].as_array().unwrap().len(), 7);
    assert_eq!(options["champions"], json!([]));
    let s = &tenant["statistics"];
    assert_eq!(s["duel"], true);
    let summary = &s["summary"];
    assert_eq!(
        (&summary["series"], &summary["games"], &summary["walkovers"]),
        (&json!(1), &json!(3), &json!(0))
    );
    assert_eq!(summary["full_length"], json!({ "count": 1, "of": 1 }));
    assert_eq!(summary["comebacks"], json!({ "count": 0, "of": 1 }));
    // O torneio conta para o rating, e os dois começaram iguais.
    assert_eq!(summary["favorite_wins"], json!({ "count": 0, "of": 0 }));
    assert!(summary["record"].is_null());
    let maps = &s["maps"]["maps"];
    let vale = item(maps, "vale-of-pnath");
    assert_eq!(
        (
            &vale["played"],
            &vale["picked"],
            &vale["picker_games"],
            &vale["picker_wins"],
            &vale["frags"],
            &vale["scored"]
        ),
        (
            &json!(1),
            &json!(1),
            &json!(1),
            &json!(1),
            &json!(15),
            &json!(1)
        )
    );
    assert_eq!(item(maps, "deep-embrace")["deciders"], 1);
    let awoken = item(maps, "awoken");
    assert_eq!(
        (
            &awoken["banned"],
            &awoken["veto_series"],
            &awoken["first_bans"]
        ),
        (&json!(1), &json!(1), &json!(1))
    );
    assert_eq!(s["maps"]["first_ban_sides"], 2);
    // Os líderes: P1 venceu 2 dos 3 mapas, 25 frags a 20.
    let leader = &s["players"][0];
    assert_eq!(leader["player"]["user_id"], p[0].id);
    assert_eq!(
        (
            &leader["games"],
            &leader["wins"],
            &leader["frags"],
            &leader["frags_against"]
        ),
        (&json!(3), &json!(2), &json!(25), &json!(20))
    );
    // Os destaques levam à série.
    let win = &s["highlights"]["biggest_win"];
    assert_eq!(
        (&win["tournament"]["slug"], &win["match"]),
        (&json!("copa"), &json!("wb-1-1"))
    );
    assert_eq!(win["a"]["team"]["members"][0]["user_id"], p[0].id);
    assert_eq!(s["highlights"]["comeback"], json!(null));
    // Pedir uma modalidade sem torneio cai na que tem.
    assert_eq!(
        ok(&app, &format!("{STATS}?team_size=3"), &bia).await["filters"]["team_size"],
        1
    );

    // P2 no mapa que ele escolheu: a perspectiva dele, sem líderes; o veto
    // continua o das séries dele, com o que ele baniu.
    let uri = format!("{STATS}?player={}&map=ruins-of-sarnath", p[1].id);
    let mine = ok(&app, &uri, &bia).await;
    assert_eq!(
        mine["filters"],
        json!({ "team_size": 1, "player": p[1].id, "map": "ruins-of-sarnath", "champion": null })
    );
    let s = &mine["statistics"];
    assert_eq!(s["summary"]["games"], 1);
    assert_eq!(
        s["summary"]["record"]["series_lost"], 1,
        "{}",
        s["summary"]["record"]
    );
    assert_eq!(s["players"], json!([]));
    let ruins = item(&s["maps"]["maps"], "ruins-of-sarnath");
    assert_eq!(
        (
            &ruins["side_games"],
            &ruins["side_wins"],
            &ruins["side_picked"]
        ),
        (&json!(1), &json!(1), &json!(1))
    );
    let blood = item(&s["maps"]["maps"], "blood-covenant");
    assert_eq!(
        (&blood["side_banned"], &blood["played"]),
        (&json!(1), &json!(0))
    );
    assert_eq!(s["highlights"]["biggest_win"]["game"], 2);
    assert!(
        s["highlights"]["biggest_win"]["b"]["focus"]
            .as_bool()
            .unwrap()
    );

    // Filtro que não vale é ignorado: mapa fora do escopo, pessoa sem mapa.
    let uri = format!("{STATS}?player={}&map=nowhere&champion=anarki", ana.id);
    let ignored = ok(&app, &uri, &bia).await;
    assert_eq!(
        ignored["filters"],
        json!({ "team_size": 1, "player": null, "map": null, "champion": null })
    );
    assert_eq!(ignored["statistics"]["summary"]["games"], 3);
}

#[tokio::test]
async fn the_tournament_and_the_member_take_their_own_filters() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    let p = vetoed_final(&app, &db, &ana).await;

    // O torneio, com o detalhe de P1: os bans dele e os que sofreu.
    let team = team_ids(&app, &ana, "copa", &[&p[0]]).await[0];
    let t = ok(&app, &format!("{COPA}/statistics?team={team}"), &bia).await;
    assert_eq!(t["options"]["stages"], json!([1]));
    assert_eq!(t["options"]["teams"].as_array().unwrap().len(), 2);
    assert_eq!(t["filters"]["team"], team);
    let s = &t["statistics"];
    assert!(s["players"].as_array().unwrap().is_empty());
    let maps = &s["maps"]["maps"];
    let keep = item(maps, "corrupted-keep");
    assert_eq!(
        (&keep["banned"], &keep["side_banned"]),
        (&json!(1), &json!(1))
    );
    let molten = item(maps, "molten-falls");
    assert_eq!(
        (&molten["banned"], &molten["side_banned"]),
        (&json!(1), &json!(0))
    );
    let deep = item(maps, "deep-embrace");
    assert_eq!(
        (&deep["played"], &deep["side_wins"], &deep["side_picked"]),
        (&json!(1), &json!(1), &json!(0))
    );
    let record = &s["summary"]["record"];
    assert_eq!(
        (
            &record["series_won"],
            &record["games_won"],
            &record["scores"]
        ),
        (
            &json!(1),
            &json!(2),
            &json!([{ "won": 2, "lost": 1, "count": 1 }])
        )
    );
    // Fase sem jogo e time de fora: ignorados.
    let other = ok(
        &app,
        &format!("{COPA}/statistics?stage=2&team=999999"),
        &bia,
    )
    .await;
    assert_eq!(
        (&other["filters"]["stage"], &other["filters"]["team"]),
        (&json!(null), &json!(null))
    );
    assert_eq!(other["statistics"]["summary"]["games"], 3);

    // O membro: os mesmos números de P1, pela escalação, e o mapa filtrado.
    let member = format!("/tenants/quake-br/members/{}/statistics", p[0].id);
    let m = ok(&app, &member, &bia).await;
    assert_eq!(m["filters"]["team_size"], 1);
    assert_eq!(m["statistics"]["maps"], s["maps"]);
    assert_eq!(m["options"]["maps"].as_array().unwrap().len(), 7);
    let m = ok(&app, &format!("{member}?map=deep-embrace"), &bia).await;
    assert_eq!(m["filters"]["map"], "deep-embrace");
    let summary = &m["statistics"]["summary"];
    assert_eq!(
        (&summary["games"], &summary["series"]),
        (&json!(1), &json!(1))
    );
}

#[tokio::test]
async fn a_champion_filter_shows_its_matchups_in_the_duel() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 2).await;
    let veto = json!({ "map_mode": "off", "champion_phase": true });
    let rules =
        json!({ "bans_per_series": 1, "mirror": false, "same_team": false, "no_repeat": null });
    start(
        &app,
        &ana,
        copa(with(
            single(1, 1),
            json!({ "veto": veto, "champion_rules": rules }),
        )),
        &[&p[0], &p[1]],
    )
    .await;
    for who in [&p[0], &p[1]] {
        let uri = format!("{COPA}/matches/wb-1-1/veto/ready");
        assert_eq!(post_empty(&app, &uri, who).await.0, StatusCode::OK);
    }
    // Dois bans (anarki e athena), depois os picks, cada um na vez de quem
    // for: clutch e eisen; P1 vence com o dele.
    let steps = format!("{COPA}/matches/wb-1-1/veto/steps");
    let mut by = Vec::new();
    for slug in ["anarki", "athena", "clutch", "eisen"] {
        let mut done = None;
        for (i, who) in p.iter().enumerate() {
            let (status, body) = post(&app, &steps, who, json!({ "champion": slug })).await;
            match status {
                StatusCode::OK => done = Some(i),
                StatusCode::CONFLICT => assert_eq!(body, err("veto.not_your_turn")),
                _ => panic!("{slug}: {body}"),
            }
            if done.is_some() {
                break;
            }
        }
        by.push(done.unwrap());
    }
    let (status, body) = report(&app, &p[0], "wb-1-1", 1, game("a", "awoken")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = confirm(&app, &p[1], "wb-1-1", 1).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (mine, theirs) = if by[2] == 0 {
        ("clutch".to_owned(), "eisen".to_owned())
    } else {
        ("eisen".to_owned(), "clutch".to_owned())
    };

    let all = ok(&app, STATS, &bia).await;
    let champions = &all["statistics"]["champions"];
    assert_eq!(champions["draft_series"], 1);
    assert_eq!(champions["first_ban_sides"], 2);
    assert_eq!(item(&champions["champions"], &mine)["presence"], 1);
    assert_eq!(all["options"]["champions"].as_array().unwrap().len(), 4);
    assert_eq!(champions["matchups"], json!([]));

    let s = ok(&app, &format!("{STATS}?champion={mine}"), &bia).await;
    assert_eq!(s["filters"]["champion"], mine.as_str());
    let champions = &s["statistics"]["champions"];
    let row = item(&champions["champions"], &mine);
    assert_eq!(
        (&row["picked"], &row["decided"], &row["wins"]),
        (&json!(1), &json!(1), &json!(1))
    );
    assert_eq!(
        champions["matchups"],
        json!([{ "slug": theirs, "name": item(&all["options"]["champions"], &theirs)["name"], "wins": 1, "losses": 0 }])
    );
    // O mapa de quem jogou o campeão; com o mapa por cima, sem draft.
    let awoken = item(&s["statistics"]["maps"]["maps"], "awoken");
    assert_eq!(
        (&awoken["side_games"], &awoken["side_wins"]),
        (&json!(1), &json!(1))
    );
    let s = ok(&app, &format!("{STATS}?champion={mine}&map=awoken"), &bia).await;
    assert_eq!(s["statistics"]["champions"]["draft_series"], 0);
    assert_eq!(
        slugs(&s["statistics"]["champions"]["champions"]),
        [mine.as_str()]
    );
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
