//! Reservas depois do início (o membro pelo botão, a organização pela seção
//! Times, a saída do reserva) e o time desfalcado esperando a organização
//! ("Manter desfalcado", e de volta quando o time perde mais alguém).

use api::realtime;

use super::*;
use crate::matches::players;
use crate::realtime::{clear, notices, outbox};

const RESERVE: &str = "/tenants/quake-br/tournaments/copa/reserve";

fn add(who: &User) -> Value {
    json!({ "user_id": who.id })
}

fn dropped(formation: &Value) -> Vec<i64> {
    formation["dropped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["user_id"].as_i64().unwrap())
        .collect()
}

#[tokio::test]
async fn members_join_the_reserves_after_the_start() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 6).await;
    let teams = formed(
        &app,
        &ana,
        tdm(2, json!({})),
        2,
        &[&p[0], &p[1], &p[2], &p[3]],
    )
    .await;
    // Antes do início, a inscrição é a de sempre.
    assert_eq!(
        post_empty(&app, RESERVE, &p[4]).await,
        (StatusCode::CONFLICT, err("tournament.not_in_progress"))
    );
    let (status, _) = put(
        &app,
        &format!("{COPA}/seeding"),
        &ana,
        json!({ "team_ids": teams }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = post_empty(&app, &format!("{COPA}/start"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // P5 entra sozinho, sem time nem check-in, e entrar de novo não muda nada.
    for _ in 0..2 {
        let (status, body) = post_empty(&app, RESERVE, &p[4]).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    }
    assert_eq!(reserves(&formation(&app, &ana).await), [p[4].id]);
    assert_eq!(
        post_empty(&app, RESERVE, &p[0]).await,
        (StatusCode::CONFLICT, err("team.player_in_team"))
    );

    // O reserva sai: fica fora do torneio, e volta pelo mesmo botão.
    let (status, _) = delete(&app, RESERVE, &p[4]).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let f = formation(&app, &ana).await;
    assert!(reserves(&f).is_empty(), "{f}");
    assert_eq!(dropped(&f), [p[4].id]);
    assert_eq!(
        delete(&app, RESERVE, &p[4]).await,
        (StatusCode::CONFLICT, err("participant.not_reserve"))
    );
    assert_eq!(
        delete(&app, RESERVE, &p[0]).await,
        (StatusCode::CONFLICT, err("participant.not_reserve"))
    );
    let (status, _) = post_empty(&app, RESERVE, &p[4]).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let f = formation(&app, &ana).await;
    assert_eq!(reserves(&f), [p[4].id]);
    assert!(dropped(&f).is_empty(), "{f}");

    // Com a opção desligada, só a organização põe de reserva.
    let (status, t) = patch(&app, COPA, &ana, json!({ "reserve_signup": false })).await;
    assert_eq!(status, StatusCode::OK, "{t}");
    assert_eq!(t["reserve_signup"], false);
    assert_eq!(
        post_empty(&app, RESERVE, &p[5]).await,
        (StatusCode::CONFLICT, err("tournament.reserves_closed"))
    );
    let uri = format!("{COPA}/teams/reserves");
    let (status, f) = post(&app, &uri, &ana, add(&p[5])).await;
    assert_eq!(status, StatusCode::OK, "{f}");
    assert_eq!(reserves(&f), [p[4].id, p[5].id]);
    assert_eq!(
        post(&app, &uri, &ana, add(&p[5])).await,
        (StatusCode::CONFLICT, err("participant.already_registered"))
    );
    assert_eq!(
        post(&app, &uri, &ana, add(&p[0])).await,
        (StatusCode::CONFLICT, err("team.player_in_team"))
    );
    assert_eq!(
        post(&app, &uri, &bia, add(&bia)).await.0,
        StatusCode::FORBIDDEN
    );
    // Quem saiu da comunidade não entra.
    let (status, _) = delete(&app, "/tenants/quake-br/me", &bia).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        post(&app, &uri, &ana, add(&bia)).await,
        (StatusCode::NOT_FOUND, err("member.not_found"))
    );
    // Só pelo link ou pela organização: o botão também não.
    let (status, _) = patch(
        &app,
        COPA,
        &ana,
        json!({ "reserve_signup": true, "admission": "invite_only" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = delete(&app, RESERVE, &p[4]).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        post_empty(&app, RESERVE, &p[4]).await,
        (StatusCode::CONFLICT, err("tournament.invite_only"))
    );
    // A organização traz de volta quem saiu do torneio.
    let (status, f) = post(&app, &uri, &ana, add(&p[4])).await;
    assert_eq!(status, StatusCode::OK, "{f}");
    assert_eq!(reserves(&f), [p[4].id, p[5].id]);

    // Os números do cabeçalho e da lista: quem joga e os reservas, fora quem
    // saiu do torneio ou da comunidade (P4, num time da chave).
    let (status, _) = delete(&app, "/tenants/quake-br/me", &p[3]).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let counts = |t: &Value| {
        (
            t["participants"].clone(),
            t["playing"].clone(),
            t["reserves"].clone(),
        )
    };
    let (_, t) = get(&app, COPA, &ana).await;
    assert_eq!(counts(&t), (json!(6), json!(3), json!(2)), "{t}");
    let (_, list) = get(&app, "/tenants/quake-br/tournaments", &ana).await;
    assert_eq!(counts(&list[0]), counts(&t));
}

/// Os times desfalcados da home de quem organiza: `(time, ativos, reservas)`.
async fn shorthanded(app: &Router, who: &User) -> Vec<(i64, i64, i64)> {
    let (status, body) = get(app, "/me/organizing", who).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["shorthanded"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            (
                s["team"].as_i64().unwrap(),
                s["active"].as_i64().unwrap(),
                s["reserves"].as_i64().unwrap(),
            )
        })
        .collect()
}

/// As não lidas de `who` com o código do time desfalcado.
async fn unread_short(app: &Router, who: &User) -> usize {
    let (status, body) = get(app, "/me/notifications?read=false", who).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["notifications"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|n| n["notice"]["code"] == "team.shorthanded")
        .count()
}

#[tokio::test]
async fn a_short_team_waits_for_the_organization() {
    let (db, _lease) = crate::db::test_db().await;
    let state = state(db.clone());
    let app = app_from(state.clone());
    let ana = user(&db, "Ana").await;
    create(&app, &ana, "quake-br").await;
    let p = players(&app, &db, &ana, 7).await;
    let who = [&p[0], &p[1], &p[2], &p[3], &p[4], &p[5]];
    let teams = started(&app, &ana, tdm(3, json!({})), 3, &who).await;
    assert!(shorthanded(&app, &ana).await.is_empty());
    let (status, _) = post_empty(&app, RESERVE, &p[6]).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    clear(&db).await;

    // P2 sai do time: o time 1 fica com 2 de 3, e a organização é avisada
    // uma vez, com o caminho da seção Times.
    let removal = json!({ "player": p[1].id, "destination": "dropped" });
    let team_uri = |team: i64, what: &str| format!("{COPA}/teams/{team}/{what}");
    let (status, body) = post(&app, &team_uri(teams[0], "removal"), &ana, removal).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(shorthanded(&app, &ana).await, [(teams[0], 2, 1)]);
    let events = outbox(&db).await;
    let short: Vec<_> = notices(&events)
        .into_iter()
        .filter(|(code, ..)| code == "team.shorthanded")
        .collect();
    assert_eq!(short.len(), 1, "{events:?}");
    assert_eq!(short[0].1, [ana.id]);
    assert_eq!(short[0].2["team_id"], teams[0]);
    assert!(events.iter().any(|e| e["kind"] == "me"), "{events:?}");
    realtime::dispatch_once(&state).await.unwrap();
    assert_eq!(unread_short(&app, &ana).await, 1);

    // "Manter desfalcado": sai da home, e o aviso vira lido.
    let (status, body) = post_empty(&app, &team_uri(teams[0], "shorthanded"), &ana).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    assert!(shorthanded(&app, &ana).await.is_empty());
    assert_eq!(unread_short(&app, &ana).await, 0);
    assert_eq!(
        post_empty(&app, &team_uri(teams[0], "shorthanded"), &ana).await,
        (StatusCode::CONFLICT, err("team.not_shorthanded"))
    );
    assert_eq!(
        post_empty(&app, &team_uri(teams[1], "shorthanded"), &ana).await,
        (StatusCode::CONFLICT, err("team.not_shorthanded"))
    );

    // P3 sai da comunidade: o time perdeu mais um e volta a esperar, com
    // aviso novo.
    clear(&db).await;
    let (status, _) = delete(&app, "/tenants/quake-br/me", &p[2]).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(shorthanded(&app, &ana).await, [(teams[0], 1, 1)]);
    let again = notices(&outbox(&db).await)
        .into_iter()
        .filter(|(code, ..)| code == "team.shorthanded")
        .count();
    assert_eq!(again, 1);
    realtime::dispatch_once(&state).await.unwrap();

    // O reserva entra no lugar de quem saiu: 2 de 3, o que ela já tinha
    // mantido, e o time não espera mais.
    let sub = json!({ "out": p[2].id, "in": p[6].id });
    let (status, body) = post(&app, &team_uri(teams[0], "substitution"), &ana, sub).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(shorthanded(&app, &ana).await.is_empty());
    assert_eq!(unread_short(&app, &ana).await, 0);

    // Ele volta para a reserva: abaixo do mantido, espera de novo.
    let removal = json!({ "player": p[6].id, "destination": "reserve" });
    let (status, body) = post(&app, &team_uri(teams[0], "removal"), &ana, removal).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(shorthanded(&app, &ana).await, [(teams[0], 1, 1)]);

    // A desistência tira o time da espera e lê o aviso.
    realtime::dispatch_once(&state).await.unwrap();
    assert_eq!(unread_short(&app, &ana).await, 1);
    let (status, _) = post_empty(&app, &team_uri(teams[0], "withdrawal"), &ana).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(shorthanded(&app, &ana).await.is_empty());
    assert_eq!(unread_short(&app, &ana).await, 0);
}

#[tokio::test]
async fn a_team_with_nothing_left_to_play_does_not_wait() {
    let (db, _lease) = crate::db::test_db().await;
    let state = state(db.clone());
    let app = app_from(state.clone());
    let ana = user(&db, "Ana").await;
    create(&app, &ana, "quake-br").await;
    let p = players(&app, &db, &ana, 8).await;
    let who: Vec<&User> = p.iter().collect();
    let teams = started(&app, &ana, tdm(2, json!({})), 2, &who).await;
    // O primeiro de cada time, na ordem da chave.
    let captains: Vec<User> = p
        .iter()
        .step_by(2)
        .map(|u| User {
            id: u.id,
            cookie: u.cookie.clone(),
        })
        .collect();
    let team_uri = |team: i64| format!("{COPA}/teams/{team}/removal");
    let remove = async |team: i64, player: &User| {
        let body = json!({ "player": player.id, "destination": "reserve" });
        let (status, body) = post(&app, &team_uri(team), &ana, body).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    };
    let b = crate::matches::bracket(&app, &ana).await;
    let key_of = |team: i64| -> String {
        b["matches"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["a"]["team_id"] == team || m["b"]["team_id"] == team)
            .unwrap()["key"]
            .as_str()
            .unwrap()
            .to_owned()
    };

    // O quarto time fica desfalcado e espera; eliminado, não espera mais, e o
    // aviso vira lido.
    remove(teams[3], &p[7]).await;
    assert_eq!(shorthanded(&app, &ana).await, [(teams[3], 1, 1)]);
    realtime::dispatch_once(&state).await.unwrap();
    assert_eq!(unread_short(&app, &ana).await, 1);
    crate::matches::favorite_wins(&app, &captains, &key_of(teams[3]), 1).await;
    assert!(shorthanded(&app, &ana).await.is_empty());
    assert_eq!(unread_short(&app, &ana).await, 0);

    // O terceiro, eliminado antes, perde um jogador sem aviso nem pendência.
    crate::matches::favorite_wins(&app, &captains, &key_of(teams[2]), 1).await;
    clear(&db).await;
    remove(teams[2], &p[5]).await;
    assert!(shorthanded(&app, &ana).await.is_empty());
    let short = notices(&outbox(&db).await)
        .into_iter()
        .filter(|(code, ..)| code == "team.shorthanded")
        .count();
    assert_eq!(short, 0);

    // O primeiro, que espera a final, espera a organização.
    remove(teams[0], &p[1]).await;
    assert_eq!(shorthanded(&app, &ana).await, [(teams[0], 1, 3)]);
}
