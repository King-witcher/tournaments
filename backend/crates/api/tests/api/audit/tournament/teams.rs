//! Os times: o sorteio e a formação antes do início, o nome, o capitão e a
//! substituição depois, a desistência do time pelo capitão, o seeding e os
//! nomes das pessoas e dos times citados que a página traz.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::{actor, all, codes, log, one};
use crate::common::*;
use crate::matches::{COPA, copa, players, single};
use crate::teams::{draw, formed, new_team, save, tdm};

#[tokio::test]
async fn drawing_and_arranging_the_teams() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    create_tournament(&app, &ana, tdm(2, json!({}))).await;
    publish(&app, &ana, "copa").await;
    register(&app, "copa", &[&p[0], &p[1], &p[2], &p[3]]).await;
    let (status, body) = draw(&app, &ana, "balanced").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let first = body["teams"][0]["id"].as_i64().unwrap();
    let mut teams = vec![
        json!({ "id": first, "members": [p[0].id, p[1].id], "captain": p[1].id }),
        new_team(&[&p[2], &p[3]]),
    ];
    for _ in 0..2 {
        // A mesma formação de novo não muda nada.
        let (status, body) = save(&app, &ana, Value::Array(teams.clone())).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        teams[1] = json!({
            "id": body["teams"][1]["id"],
            "members": [p[2].id, p[3].id],
            "captain": p[2].id,
        });
    }

    let items = log(&app, &ana, "copa").await;
    assert_eq!(codes(&items)[..2], ["team.formation_changed", "team.drawn"]);
    let drawn = one(&items, "team.drawn");
    assert_eq!(actor(drawn), ana.id);
    assert_eq!(
        drawn["details"],
        json!({ "method": "balanced", "teams": 2 })
    );
    // A formação inteira, antes e depois, pelos ids (os novos sem id).
    let changes = &one(&items, "team.formation_changed")["changes"]["teams"];
    let after = &changes["to"];
    assert_eq!(
        after,
        &json!([
            { "id": first, "members": [p[0].id, p[1].id], "captain": p[1].id },
            { "id": null, "members": [p[2].id, p[3].id], "captain": p[2].id },
        ])
    );
    assert_eq!(changes["from"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn the_team_after_the_start() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    let who = [&p[0], &p[1], &p[2], &p[3]];
    let teams = formed(&app, &ana, tdm(2, single(3, 3)), 2, &who).await;
    let order = json!({ "team_ids": teams });
    let (status, body) = put(&app, &format!("{COPA}/seeding"), &ana, order).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = post_empty(&app, &format!("{COPA}/start"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let team = format!("{COPA}/teams/{}", teams[0]);
    // O capitão dá o nome; o organizador troca o capitão (e o nome igual não
    // conta).
    let (status, body) = patch(&app, &team, &p[0], json!({ "name": "Os Bons" })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let captain = json!({ "name": "Os Bons", "captain": p[1].id });
    let (status, body) = patch(&app, &team, &ana, captain).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let sub = json!({ "out": p[0].id, "in": bia.id });
    let (status, body) = post(&app, &format!("{team}/substitution"), &ana, sub).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // O capitão desiste pelo time.
    let (status, body) = post_empty(&app, &format!("{COPA}/withdrawal"), &p[1]).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    let items = log(&app, &ana, "copa").await;
    assert_eq!(
        codes(&items)[..4],
        [
            "team.withdrew",
            "team.substituted",
            "team.roster_changed",
            "team.roster_changed",
        ]
    );
    let target = json!({ "type": "team", "id": teams[0], "label": "Os Bons", "name": null });
    for item in &items[..4] {
        assert_eq!(item["target"], target, "{item}");
    }
    let roster = all(&items, "team.roster_changed");
    assert_eq!(
        (actor(roster[1]), &roster[1]["changes"]),
        (
            &json!(p[0].id),
            &json!({ "name": { "from": null, "to": "Os Bons" } })
        )
    );
    assert_eq!(
        (actor(roster[0]), &roster[0]["changes"]),
        (
            &json!(ana.id),
            &json!({ "captain": { "from": p[0].id, "to": p[1].id } })
        )
    );
    assert_eq!(items[1]["details"], json!({ "out": p[0].id, "in": bia.id }));
    assert_eq!(actor(&items[0]), p[1].id);
}

#[tokio::test]
async fn seeding_by_hand_and_by_draw() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 3).await;
    // Sem check-in: todos os inscritos são elegíveis.
    create_tournament(&app, &ana, copa(json!({}))).await;
    publish(&app, &ana, "copa").await;
    register(&app, "copa", &[&p[0], &p[1], &p[2]]).await;
    let ids = team_ids(&app, &ana, "copa", &[&p[0], &p[1], &p[2]]).await;
    let uri = format!("{COPA}/seeding");
    let order = json!({ "team_ids": [ids[2], ids[0], ids[1]] });
    for _ in 0..2 {
        // A mesma ordem de novo não muda nada.
        let (status, body) = put(&app, &uri, &ana, order.clone()).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let (status, body) = post_empty(&app, &format!("{uri}/shuffle"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let items = log(&app, &ana, "copa").await;
    let seeded = all(&items, "team.seeding_changed");
    assert_eq!(seeded.len(), 2, "{:?}", codes(&items));
    assert_eq!(seeded[0]["details"], json!({ "shuffled": true }));
    assert_eq!(seeded[1]["details"], json!({ "shuffled": false }));
    // Antes, a ordem de inscrição (ninguém tinha seed).
    assert_eq!(
        seeded[1]["changes"],
        json!({ "team_ids": { "from": ids, "to": [ids[2], ids[0], ids[1]] } })
    );
    // Os times da ordem com o nome de agora: no duelo, o do jogador.
    let teams = &first_page(&app, &ana).await["teams"];
    assert_eq!(
        teams[ids[0].to_string()],
        json!({ "name": null, "captain": "P1", "solo": true })
    );
    assert_eq!(teams.as_object().unwrap().len(), 3);
}

/// A primeira página do registro do torneio `copa`, com os nomes das
/// pessoas e dos times citados.
async fn first_page(app: &axum::Router, who: &User) -> Value {
    let (status, page) = get(app, &format!("{COPA}/audit"), who).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    page
}

#[tokio::test]
async fn the_page_names_the_people_and_teams_cited() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    let who = [&p[0], &p[1], &p[2], &p[3]];
    let teams = formed(&app, &ana, tdm(2, json!({})), 2, &who).await;
    let uri = format!("{COPA}/teams/{}", teams[0]);
    let (status, body) = patch(&app, &uri, &ana, json!({ "name": "Alfa" })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // P2 e P3 trocam de time; P4 vira o capitão do outro.
    let arranged = json!([
        { "id": teams[0], "members": [p[0].id, p[2].id], "captain": p[0].id },
        { "id": teams[1], "members": [p[1].id, p[3].id], "captain": p[3].id },
    ]);
    let (status, body) = save(&app, &ana, arranged).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // Iniciado, para a conta de P3 ser excluída com ele no time (como a
    // exclusão deixa os nomes).
    let order = json!({ "team_ids": teams });
    let (status, body) = put(&app, &format!("{COPA}/seeding"), &ana, order).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = post_empty(&app, &format!("{COPA}/start"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let mut tx = db.begin().await.unwrap();
    for sql in [
        "update tenant_members set left_at = now() where user_id = $1",
        "update tenant_members set nickname = '' where user_id = $1",
        "update users set display_name = '', deleted_at = now() where id = $1",
    ] {
        sqlx::query(sql)
            .bind(p[2].id)
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    tx.commit().await.unwrap();

    let page = first_page(&app, &ana).await;
    let formation = page["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["action"] == "team.formation_changed")
        .unwrap();
    // O nome do time que tem nome vai junto, antes e depois.
    let changes = &formation["changes"]["teams"];
    assert_eq!(changes["from"][0]["name"], "Alfa");
    assert_eq!(changes["to"][0]["name"], "Alfa");
    assert!(changes["to"][1].get("name").is_none(), "{changes}");
    let people = &page["people"];
    assert_eq!(
        people,
        &json!({
            p[0].id.to_string(): "P1",
            p[1].id.to_string(): "P2",
            p[2].id.to_string(): "",
            p[3].id.to_string(): "P4",
        })
    );
    assert_eq!(
        page["teams"],
        json!({
            teams[0].to_string(): { "name": "Alfa", "captain": "P1", "solo": false },
            teams[1].to_string(): { "name": null, "captain": "P4", "solo": false },
        })
    );
}

#[tokio::test]
async fn a_player_taken_out_of_the_team() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 6).await;
    let who = [&p[0], &p[1], &p[2], &p[3], &p[4], &p[5]];
    let teams = crate::teams::started(&app, &ana, tdm(3, json!({})), 3, &who).await;
    let team = format!("{COPA}/teams/{}/removal", teams[0]);
    // O capitão (P1) sai por último, e a capitania passa a quem ficou.
    for (player, to) in [(&p[1], "reserve"), (&p[0], "dropped")] {
        let body = json!({ "player": player.id, "destination": to });
        let (status, body) = post(&app, &team, &ana, body).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }

    let items = log(&app, &ana, "copa").await;
    let removed = all(&items, "team.player_removed");
    assert_eq!(removed.len(), 2);
    assert_eq!(actor(removed[0]), ana.id);
    assert_eq!(removed[0]["target"]["id"], teams[0]);
    assert_eq!(
        (&removed[0]["details"], &removed[1]["details"]),
        (
            &json!({
                "player": p[0].id,
                "destination": "dropped",
                "captain": { "from": p[0].id, "to": p[2].id },
            }),
            &json!({ "player": p[1].id, "destination": "reserve" })
        )
    );
}

#[tokio::test]
async fn a_player_leaves_the_team() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    let who = [&p[0], &p[1], &p[2], &p[3]];
    let teams = crate::teams::started(&app, &ana, tdm(2, json!({})), 2, &who).await;
    // O capitão sai: a capitania passa ao colega.
    let (status, body) = post_empty(&app, &format!("{COPA}/team-departure"), &p[0]).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    let items = log(&app, &ana, "copa").await;
    let left = one(&items, "team.player_left");
    assert_eq!(actor(left), p[0].id);
    assert_eq!(left["target"]["id"], teams[0]);
    assert_eq!(
        left["details"],
        json!({ "captain": { "from": p[0].id, "to": p[1].id } })
    );
}

#[tokio::test]
async fn merging_two_teams() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    let who = [&p[0], &p[1], &p[2], &p[3]];
    let teams = crate::teams::started(&app, &ana, tdm(2, json!({})), 2, &who).await;
    let removal = json!({ "player": p[1].id, "destination": "reserve" });
    let uri = format!("{COPA}/teams/{}/removal", teams[0]);
    let (status, body) = post(&app, &uri, &ana, removal).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // P3, o capitão do outro time, entra no lugar de P1, o capitão deste: as
    // duas capitanias passam. Depois, os times se juntam.
    let sub = json!({ "out": p[0].id, "in": p[2].id });
    let uri = format!("{COPA}/teams/{}/substitution", teams[0]);
    let (status, body) = post(&app, &uri, &ana, sub).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let merge = json!({ "from": teams[1], "players": [p[3].id] });
    let uri = format!("{COPA}/teams/{}/merge", teams[0]);
    let (status, body) = post(&app, &uri, &ana, merge).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let items = log(&app, &ana, "copa").await;
    assert_eq!(
        codes(&items)[..3],
        ["team.merged", "team.withdrew", "team.substituted"]
    );
    let merged = one(&items, "team.merged");
    assert_eq!(actor(merged), ana.id);
    assert_eq!(merged["target"]["id"], teams[0]);
    assert_eq!(
        merged["details"],
        json!({ "from": teams[1], "players": [p[3].id] })
    );
    let withdrew = one(&items, "team.withdrew");
    assert_eq!(
        (actor(withdrew), &withdrew["target"]["id"]),
        (&json!(ana.id), &json!(teams[1]))
    );
    let substituted = one(&items, "team.substituted");
    assert_eq!(
        substituted["details"],
        json!({
            "out": p[0].id,
            "in": p[2].id,
            "from": teams[1],
            "captain": { "from": p[0].id, "to": p[2].id },
            "from_captain": { "from": p[2].id, "to": p[3].id },
        })
    );
    // Os nomes de quem saiu e entrou e o time de onde veio.
    let page = first_page(&app, &ana).await;
    assert_eq!(page["people"][p[2].id.to_string()], "P3");
    // O time desistido guarda o capitão de quando desistiu (P4, que veio).
    assert_eq!(page["teams"][teams[1].to_string()]["captain"], "P4");
}

#[tokio::test]
async fn reserves_after_the_start_and_a_team_kept_short() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 6).await;
    let who = [&p[0], &p[1], &p[2], &p[3]];
    let teams = crate::teams::started(&app, &ana, tdm(2, json!({})), 2, &who).await;
    let reserve = format!("{COPA}/reserve");
    let (status, _) = post_empty(&app, &reserve, &p[4]).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = delete(&app, &reserve, &p[4]).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = post_empty(&app, &reserve, &p[4]).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let add = json!({ "user_id": p[5].id });
    let (status, body) = post(&app, &format!("{COPA}/teams/reserves"), &ana, add).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let removal = json!({ "player": p[1].id, "destination": "dropped" });
    let team = |what: &str| format!("{COPA}/teams/{}/{what}", teams[0]);
    let (status, body) = post(&app, &team("removal"), &ana, removal).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = post_empty(&app, &team("shorthanded"), &ana).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    let items = log(&app, &ana, "copa").await;
    let joined = all(&items, "participant.reserve_joined");
    assert_eq!(joined.len(), 2);
    assert_eq!(actor(joined[0]), p[4].id);
    assert_eq!(joined[0]["target"]["id"], p[4].id);
    assert_eq!(joined[0]["details"], json!({ "returned": true }));
    assert_eq!(joined[1]["details"], json!({}));
    let left = one(&items, "participant.reserve_left");
    assert_eq!(actor(left), p[4].id);
    let added = one(&items, "participant.reserve_added");
    assert_eq!(actor(added), ana.id);
    assert_eq!(added["target"]["id"], p[5].id);
    let kept = one(&items, "team.shorthanded_kept");
    assert_eq!(kept["target"]["id"], teams[0]);
    assert_eq!(kept["details"], json!({ "players": 1 }));
}
