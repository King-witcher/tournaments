//! Jogadores entre times no TDM em andamento: a substituição trazendo
//! alguém de outro time da chave (que fica desfalcado; o desistido pode
//! ficar vazio) e juntar dois times, em que o outro desiste (W.O. no todos
//! contra todos, sem pareamento no suíço).

use super::*;
use crate::matches::{
    MAPS, bracket, detail, favorite_wins, game, keys_in, players, set_game, single, table,
};

fn team_uri(team: i64, action: &str) -> String {
    format!("{COPA}/teams/{team}/{action}")
}

async fn merge(
    app: &Router,
    who: &User,
    team: i64,
    from: i64,
    players: &[&User],
) -> (StatusCode, Value) {
    let ids: Vec<i64> = players.iter().map(|p| p.id).collect();
    let body = json!({ "from": from, "players": ids });
    post(app, &team_uri(team, "merge"), who, body).await
}

async fn substitute(
    app: &Router,
    who: &User,
    team: i64,
    out: &User,
    sub: &User,
) -> (StatusCode, Value) {
    let body = json!({ "out": out.id, "in": sub.id });
    post(app, &team_uri(team, "substitution"), who, body).await
}

async fn remove(app: &Router, who: &User, team: i64, player: &User) {
    let body = json!({ "player": player.id, "destination": "reserve" });
    let (status, body) = post(app, &team_uri(team, "removal"), who, body).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

/// O time `id` da formação.
fn team(formation: &Value, id: i64) -> &Value {
    formation["teams"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == id)
        .unwrap_or_else(|| panic!("sem o time {id}: {formation}"))
}

fn members(team: &Value) -> Vec<i64> {
    team["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["user_id"].as_i64().unwrap())
        .collect()
}

/// As partidas da chave `b` com o time `id`.
fn matches_of(b: &Value, id: i64) -> Vec<&Value> {
    b["matches"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["a"]["team_id"] == id || m["b"]["team_id"] == id)
        .collect()
}

/// Os avisos `code` no outbox, com quem recebe.
async fn notices(db: &sqlx::PgPool, code: &str) -> Vec<Value> {
    crate::realtime::outbox(db)
        .await
        .into_iter()
        .filter(|e| e["kind"] == "notice" && e["notice"]["code"] == code)
        .map(|e| e["users"].clone())
        .collect()
}

#[tokio::test]
async fn a_substitute_comes_from_another_team() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 8).await;
    let who: Vec<&User> = p.iter().collect();
    let t = started(&app, &ana, tdm(2, json!({})), 2, &who).await;
    crate::realtime::clear(&db).await;

    // O último jogador na comunidade de um time que não desistiu não vem:
    // para isso há o juntar.
    remove(&app, &ana, t[1], &p[3]).await;
    assert_eq!(
        substitute(&app, &ana, t[0], &p[1], &p[2]).await,
        (StatusCode::CONFLICT, err("team.last_active_player"))
    );

    // P5, capitão do terceiro time, entra no lugar de P2: o time dele fica
    // desfalcado, com P6 de capitão, e ele recebe o aviso.
    let (status, f) = substitute(&app, &ana, t[0], &p[1], &p[4]).await;
    assert_eq!(status, StatusCode::OK, "{f}");
    assert_eq!(members(team(&f, t[0])), [p[0].id, p[4].id]);
    assert_eq!(members(team(&f, t[2])), [p[5].id]);
    assert_eq!(team(&f, t[2])["captain"], p[5].id);
    assert!(team(&f, t[2])["former_captain"].is_null());
    assert_eq!(reserves(&f), [p[1].id, p[3].id]);
    assert_eq!(notices(&db, "team.moved").await, [json!([p[4].id])]);
    let d = detail(&app, &ana, "wb-1-2").await;
    assert!(d["summary"]["result"].is_null(), "sem W.O.: {d}");

    // O terceiro time desiste; o último dele vem para o quarto, e o time fica
    // vazio, na chave, com o último capitão.
    let (status, body) = post_empty(&app, &team_uri(t[2], "withdrawal"), &ana).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let (status, f) = substitute(&app, &ana, t[3], &p[7], &p[5]).await;
    assert_eq!(status, StatusCode::OK, "{f}");
    let empty = team(&f, t[2]);
    assert_eq!(members(empty), Vec::<i64>::new());
    assert_eq!(
        (
            &empty["captain"],
            &empty["former_captain"],
            &empty["withdrawn"]
        ),
        (&json!(p[5].id), &json!("P6"), &json!(true))
    );
    // Ele ainda pode ser capitão do time novo (o vazio desistiu).
    let (status, f) = patch(
        &app,
        &format!("{COPA}/teams/{}", t[3]),
        &ana,
        json!({ "captain": p[5].id }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{f}");
    let b = bracket(&app, &ana).await;
    assert_eq!(b["entrants"].as_array().unwrap().len(), 4, "{b}");
    let d = detail(&app, &ana, "wb-1-2").await;
    assert_eq!(d["summary"]["result"]["walkover"], true, "{d}");

    // Desfeito o início, o time vazio some; os outros ficam.
    let (status, body) = delete(&app, &format!("{COPA}/start"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let f = formation(&app, &ana).await;
    let ids: Vec<&Value> = f["teams"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| &t["id"])
        .collect();
    assert_eq!(ids, [&json!(t[0]), &json!(t[1]), &json!(t[3])]);
    assert_eq!(members(team(&f, t[3])), [p[5].id, p[6].id]);
}

#[tokio::test]
async fn merging_in_a_round_robin_is_a_walkover_in_everything_left() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 8).await;
    let who: Vec<&User> = p.iter().collect();
    let body = tdm(2, table("round_robin", json!({ "best_of": 1 })));
    let t = started(&app, &ana, body, 2, &who).await;
    let full = || {
        (
            StatusCode::CONFLICT,
            json!({ "error": "team.full", "params": { "max": 2 } }),
        )
    };

    // Sem vaga, não junta.
    assert_eq!(merge(&app, &ana, t[0], t[1], &[&p[2]]).await, full());
    remove(&app, &ana, t[0], &p[1]).await;
    assert_eq!(
        merge(&app, &ana, t[0], t[0], &[&p[0]]).await,
        (StatusCode::UNPROCESSABLE_ENTITY, err("team.merge_invalid"))
    );
    assert_eq!(merge(&app, &ana, t[0], t[1], &[&p[2], &p[3]]).await, full());
    for wrong in [&[][..], &[&p[4]], &[&p[2], &p[2]]] {
        assert_eq!(
            merge(&app, &ana, t[0], t[1], wrong).await,
            (StatusCode::UNPROCESSABLE_ENTITY, err("team.member_invalid"))
        );
    }
    assert_eq!(
        merge(&app, &bia, t[0], t[1], &[&p[2]]).await.0,
        StatusCode::FORBIDDEN
    );
    crate::realtime::clear(&db).await;

    // P3, capitão do segundo time, vem; o segundo time desiste com P4 e
    // continua com P3 de capitão: o nome do time sem nome não muda.
    let (status, f) = merge(&app, &ana, t[0], t[1], &[&p[2]]).await;
    assert_eq!(status, StatusCode::OK, "{f}");
    assert_eq!(members(team(&f, t[0])), [p[0].id, p[2].id]);
    let other = team(&f, t[1]);
    assert_eq!(
        (
            members(other),
            &other["captain"],
            &other["former_captain"],
            &other["withdrawn"]
        ),
        (vec![p[3].id], &json!(p[2].id), &json!("P3"), &json!(true))
    );
    assert_eq!(notices(&db, "team.moved").await, [json!([p[2].id])]);

    // Todas as séries do time desistido viram W.O.
    let b = bracket(&app, &ana).await;
    let theirs = matches_of(&b, t[1]);
    assert_eq!(theirs.len(), 3);
    for m in theirs {
        assert_eq!(
            (&m["state"], &m["result"]["confirmed_via"]),
            (&json!("completed"), &json!("withdrawal")),
            "{m}"
        );
    }
    // O desistido não junta mais nada, nem é juntado.
    assert_eq!(
        merge(&app, &ana, t[2], t[1], &[&p[3]]).await,
        (StatusCode::CONFLICT, err("team.withdrawn"))
    );

    // Quem saiu da comunidade sai do time para dar lugar a quem chega.
    let (status, _) = delete(&app, "/tenants/quake-br/me", &p[5]).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, f) = merge(&app, &ana, t[2], t[3], &[&p[6]]).await;
    assert_eq!(status, StatusCode::OK, "{f}");
    assert_eq!(members(team(&f, t[2])), [p[4].id, p[6].id]);
    assert!(reserves(&f).contains(&p[5].id), "{f}");
}

/// Joga, com vitória do seed melhor, as séries prontas da rodada `round` do
/// suíço (`captains`: o primeiro jogador de cada time, na ordem da chave).
async fn play(app: &Router, captains: &[User], round: u16) {
    let b = bracket(app, &captains[0]).await;
    for key in keys_in(&b, "ready") {
        if key.starts_with(&format!("sw-{round}-")) {
            favorite_wins(app, captains, &key, 1).await;
        }
    }
}

#[tokio::test]
async fn a_team_merged_away_in_the_swiss_keeps_its_points_and_is_not_paired() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 12).await;
    let who: Vec<&User> = p.iter().collect();
    let body = tdm(2, table("swiss", json!({ "best_of": 1, "rounds": 3 })));
    let t = started(&app, &ana, body, 2, &who).await;
    // O primeiro de cada time, na ordem da chave.
    let captains: Vec<User> = p
        .iter()
        .step_by(2)
        .map(|u| User {
            id: u.id,
            cookie: u.cookie.clone(),
        })
        .collect();
    play(&app, &captains, 1).await;

    // O primeiro time (venceu a rodada 1) vai para o segundo, com P2.
    remove(&app, &ana, t[1], &p[3]).await;
    let (status, f) = merge(&app, &ana, t[1], t[0], &[&p[1]]).await;
    assert_eq!(status, StatusCode::OK, "{f}");
    let b = bracket(&app, &ana).await;
    let second: Vec<&Value> = matches_of(&b, t[0])
        .into_iter()
        .filter(|m| m["round"] == 2)
        .collect();
    assert_eq!(second.len(), 1);
    assert_eq!(second[0]["result"]["confirmed_via"], "withdrawal");

    // A rodada 3 sai sem ele: 5 times, dois pares e um bye.
    play(&app, &captains, 2).await;
    let third: Vec<(i64, Option<i64>)> =
        sqlx::query_as("select side_a, side_b from stage_pairings where round = 3 order by number")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(third.len(), 3, "{third:?}");
    assert!(third.iter().all(|r| r.0 != t[0] && r.1 != Some(t[0])));
    assert_eq!(third[2].1, None);
    // Os pontos ficam: venceu a rodada 1, perdeu a 2 por W.O.
    let b = bracket(&app, &ana).await;
    let row = b["table"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["team_id"] == t[0])
        .unwrap();
    assert_eq!(
        (&row["points"], &row["wins"], &row["losses"]),
        (&json!(1), &json!(1), &json!(1))
    );
}

/// A escalação do mapa `n` da série `key`: `(lado, jogador)`, por lado.
async fn lineup(db: &sqlx::PgPool, key: &str, n: i16) -> Vec<(String, i64)> {
    sqlx::query_as(
        r#"select x.side, x.user_id from match_game_players x
           join match_games g on g.id = x.game_id
           where g.match_key = $1 and g.number = $2
           order by x.side collate "C", x.user_id"#,
    )
    .bind(key)
    .bind(n)
    .fetch_all(db)
    .await
    .unwrap()
}

#[tokio::test]
async fn a_game_in_a_series_of_an_emptied_team_keeps_who_played_for_it() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 8).await;
    let who: Vec<&User> = p.iter().collect();
    let t = started(&app, &ana, tdm(2, single(3, 3)), 2, &who).await;
    let b = bracket(&app, &ana).await;
    // A primeira série do time: a chave, o lado dele e o adversário.
    let series = |id: i64| -> (String, &'static str, i64) {
        let m = matches_of(&b, id)[0];
        let (side, other) = if m["a"]["team_id"] == id {
            ("a", &m["b"])
        } else {
            ("b", &m["a"])
        };
        let key = m["key"].as_str().unwrap().to_owned();
        (key, side, other["team_id"].as_i64().unwrap())
    };
    // Traz `player` para o time `to` no lugar do segundo jogador dele.
    let bring = async |to: i64, player: i64| {
        let out = members(team(&formation(&app, &ana).await, to))[1];
        let body = json!({ "out": out, "in": player });
        let (status, f) = post(&app, &team_uri(to, "substitution"), &ana, body).await;
        assert_eq!(status, StatusCode::OK, "{f}");
        f
    };

    // O quarto time joga o mapa 1 e desiste; P7 vai para outro time e P8,
    // para o adversário da série.
    let (key, side, rival) = series(t[3]);
    let (status, body) = set_game(&app, &ana, &key, 1, game(side, MAPS[0]), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = post_empty(&app, &team_uri(t[3], "withdrawal"), &ana).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let elsewhere = *t[..3].iter().find(|id| **id != rival).unwrap();
    bring(elsewhere, p[6].id).await;
    let f = bring(rival, p[7].id).await;
    // Vazio, guarda o capitão de quando desistiu, que não muda mais.
    let empty = team(&f, t[3]);
    assert_eq!(members(empty), Vec::<i64>::new());
    assert_eq!(
        (&empty["captain"], &empty["former_captain"]),
        (&json!(p[6].id), &json!("P7"))
    );
    let uri = format!("{COPA}/teams/{}", t[3]);
    assert_eq!(
        patch(&app, &uri, &ana, json!({ "captain": p[7].id })).await,
        (StatusCode::CONFLICT, err("team.withdrawn"))
    );

    // A organização lança o mapa 2: pelo time vazio, quem jogou o mapa 1 por
    // ele, menos quem agora joga pelo adversário.
    let rival_side = if side == "a" { "b" } else { "a" };
    let (status, body) = set_game(&app, &ana, &key, 2, game(rival_side, MAPS[1]), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let rivals = members(team(&formation(&app, &ana).await, rival));
    let mut expected: Vec<(String, i64)> = rivals
        .iter()
        .map(|u| (rival_side.to_owned(), *u))
        .chain([(side.to_owned(), p[6].id)])
        .collect();
    expected.sort();
    assert_eq!(lineup(&db, &key, 2).await, expected);

    // O terceiro time desiste sem ter jogado e fica vazio: um mapa na série
    // dele não tem escalação.
    let (key, _, _) = series(t[2]);
    let (status, body) = post_empty(&app, &team_uri(t[2], "withdrawal"), &ana).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let theirs = members(team(&formation(&app, &ana).await, t[2]));
    for (to, player) in [t[0], t[1]].into_iter().zip(theirs) {
        bring(to, player).await;
    }
    assert!(members(team(&formation(&app, &ana).await, t[2])).is_empty());
    assert_eq!(
        set_game(&app, &ana, &key, 1, game("a", MAPS[0]), None).await,
        (StatusCode::CONFLICT, err("match.lineup_unknown"))
    );
}
