//! TDM: modo e tamanho do time andam juntos e congelam no início; o time não
//! passa do tamanho; o nome é único no torneio; trocar o modo refaz os
//! times; depois do início só o substituto entra (sem contar nas vagas); a
//! escolha simultânea de campeões é de um jogador do time do lado.

use super::*;
use crate::teams::{formed, started, tdm};

async fn ids(db: &PgPool) -> (i64, i64) {
    sqlx::query_as("select tenant_id, id from tournaments")
        .fetch_one(db)
        .await
        .unwrap()
}

#[tokio::test]
async fn mode_and_team_size_go_together() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    create_tournament(&app, &ana, duel("copa")).await;
    for (sql, name) in [
        (
            "update tournaments set mode = 'tdm'",
            "tournaments_mode_team_size",
        ),
        (
            "update tournaments set team_size = 2",
            "tournaments_mode_team_size",
        ),
        (
            "update tournaments set mode = 'ffa', team_size = 2",
            "tournaments_mode_check",
        ),
        (
            "update tournaments set mode = 'tdm', team_size = 5",
            "tournaments_team_size_check",
        ),
        (
            "update tournaments set team_pick_seconds = 10",
            "tournaments_team_pick_seconds_check",
        ),
    ] {
        assert_eq!(rejected(exec(&db, sql).await), rule(CHECK, name), "{sql}");
    }
}

#[tokio::test]
async fn switching_the_mode_redoes_the_teams_in_the_database() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    create_tournament(&app, &ana, duel("copa")).await;
    publish(&app, &ana, "copa").await;
    register(&app, "copa", &[&ana, &bia]).await;
    exec(&db, "update tournaments set mode = 'tdm', team_size = 2")
        .await
        .unwrap();
    assert_eq!(count(&db, "select count(*) from teams").await, 0);
    assert_eq!(
        count(
            &db,
            "select count(*) from participants where team_id is null"
        )
        .await,
        2
    );
    exec(&db, "update tournaments set mode = 'duel', team_size = 1")
        .await
        .unwrap();
    assert_eq!(count(&db, "select count(*) from teams").await, 2);
}

#[tokio::test]
async fn a_team_holds_at_most_its_size_and_a_unique_name() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = crate::matches::players(&app, &db, &ana, 5).await;
    let teams = formed(
        &app,
        &ana,
        tdm(2, json!({})),
        2,
        &[&p[0], &p[1], &p[2], &p[3]],
    )
    .await;
    register(&app, "copa", &[&p[4]]).await;
    let third = format!(
        "update participants set team_id = {} where user_id = {}",
        teams[0], p[4].id
    );
    assert_eq!(
        rejected(exec(&db, &third).await),
        rule(CHECK, "teams_tdm_size")
    );
    exec(
        &db,
        &format!("update teams set name = 'Os Bons' where id = {}", teams[0]),
    )
    .await
    .unwrap();
    let same = format!("update teams set name = 'OS BONS' where id = {}", teams[1]);
    assert_eq!(
        rejected(exec(&db, &same).await),
        rule(UNIQUE, "teams_name_key")
    );

    // O capitão que cancela passa o time adiante (sem levar o time junto).
    exec(
        &db,
        &format!("delete from participants where user_id = {}", p[0].id),
    )
    .await
    .unwrap();
    let sql = format!("select captain from teams where id = {}", teams[0]);
    let captain: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(captain, p[1].id);
}

#[tokio::test]
async fn after_the_start_only_a_substitute_comes_in() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    let p = crate::matches::players(&app, &db, &ana, 4).await;
    let body = tdm(2, json!({ "max_participants": 4 }));
    let teams = started(&app, &ana, body, 2, &[&p[0], &p[1], &p[2], &p[3]]).await;
    let (tenant, tournament) = ids(&db).await;

    assert_eq!(
        rejected(exec(&db, "update tournaments set team_size = 3").await),
        rule(CHECK, "tournaments_mode_started_frozen")
    );
    assert_eq!(
        rejected(exec(&db, "update tournaments set team_pick_seconds = 90").await),
        rule(CHECK, "tournaments_veto_started_frozen")
    );
    // Sem time, só como reserva, sem check-in (e fora das vagas).
    let cy = member(&app, &db, &ana, "Cy").await;
    let loose = |user: &User, checked_in: &str| {
        format!(
            "insert into participants (tenant_id, tournament_id, user_id, checked_in_at)
             values ({tenant}, {tournament}, {}, {checked_in})",
            user.id
        )
    };
    assert_eq!(
        rejected(exec(&db, &loose(&cy, "now()")).await),
        rule(CHECK, "participants_started_frozen")
    );
    exec(&db, &loose(&cy, "null")).await.unwrap();
    // No time, entra, mesmo com as vagas cheias (o time tem um a mais no
    // commit: sai alguém na mesma transação).
    let mut tx = db.begin().await.unwrap();
    for sql in [
        format!(
            "insert into participants (tenant_id, tournament_id, user_id, team_id)
             values ({tenant}, {tournament}, {}, {})",
            bia.id, teams[0]
        ),
        format!(
            "update participants set team_id = null where user_id = {}",
            p[1].id
        ),
    ] {
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    tx.commit().await.unwrap();
    assert_eq!(count(&db, "select count(*) from participants").await, 6);

    // Encerrado, ninguém entra de reserva, e quem saiu do torneio não volta.
    let dee = member(&app, &db, &ana, "Dee").await;
    let out = |at: &str| {
        format!(
            "update participants set dropped_at = {at} where user_id = {}",
            cy.id
        )
    };
    exec(&db, &out("now()")).await.unwrap();
    set_status(&db, "copa", "finished").await;
    assert_eq!(
        rejected(exec(&db, &loose(&dee, "null")).await),
        rule(CHECK, "participants_started_frozen")
    );
    assert_eq!(
        rejected(exec(&db, &out("null")).await),
        rule(CHECK, "participants_started_frozen")
    );
}

#[tokio::test]
async fn a_team_pick_is_of_a_player_of_that_side() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = crate::matches::players(&app, &db, &ana, 4).await;
    let body = tdm(
        2,
        json!({ "veto": { "map_mode": "off", "champion_phase": true } }),
    );
    let teams = started(&app, &ana, body, 2, &[&p[0], &p[1], &p[2], &p[3]]).await;
    let uri = format!("{COPA}/matches/wb-1-1/veto/ready");
    for who in &p {
        let (status, body) = post_empty(&app, &uri, who).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let (tenant, tournament) = ids(&db).await;
    let anarki: i64 = sqlx::query_scalar("select id from champions where slug = 'anarki'")
        .fetch_one(&db)
        .await
        .unwrap();
    let event = |side: &str, player: &str, kind: &str, pick_game: &str, gave_way: bool| {
        format!(
            "insert into match_veto_events (tenant_id, tournament_id, stage, match_key, side_a,
                 side_b, kind, game, side, champion_id, player_id, pick_game, gave_way)
             values ({tenant}, {tournament}, 1, 'wb-1-1', {}, {}, '{kind}', 1, '{side}', {anarki},
                     {player}, {pick_game}, {gave_way})",
            teams[0], teams[1]
        )
    };
    let pick = |side: &str, player: i64, kind: &str| {
        let pick_game = if kind == "pick" { "1" } else { "null" };
        event(side, &player.to_string(), kind, pick_game, false)
    };
    // P3 é do lado b.
    assert_eq!(
        rejected(exec(&db, &pick("a", p[2].id, "pick")).await),
        rule(CHECK, "match_veto_events_player_team")
    );
    // Só pick de campeão leva jogador.
    assert_eq!(
        rejected(exec(&db, &pick("a", p[1].id, "ban")).await),
        rule(CHECK, "match_veto_events_player")
    );
    // O pick de campeão diz a partida a que se destina, a em andamento ou
    // uma seguinte; e só o da janela simultânea diz se cedeu.
    for (pick_game, gave_way, player) in [("null", false, "null"), ("0", false, "null")] {
        assert_eq!(
            rejected(exec(&db, &event("a", player, "pick", pick_game, gave_way)).await),
            rule(CHECK, "match_veto_events_pick_game")
        );
    }
    assert_eq!(
        rejected(exec(&db, &event("a", "null", "pick", "2", true)).await),
        rule(CHECK, "match_veto_events_gave_way")
    );
    exec(&db, &pick("a", p[1].id, "pick")).await.unwrap();
}

#[tokio::test]
async fn whoever_drops_out_is_teamless_and_only_after_the_start() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = crate::matches::players(&app, &db, &ana, 4).await;
    let teams = formed(
        &app,
        &ana,
        tdm(2, json!({})),
        2,
        &[&p[0], &p[1], &p[2], &p[3]],
    )
    .await;
    let drop = |user: &User| {
        format!(
            "update participants set team_id = null, dropped_at = now() where user_id = {}",
            user.id
        )
    };
    // Antes do início, quem não joga cancela a inscrição.
    assert_eq!(
        rejected(exec(&db, &drop(&p[1])).await),
        rule(CHECK, "participants_dropped_after_start")
    );
    let order = json!({ "team_ids": teams });
    let (status, body) = put(&app, &format!("{COPA}/seeding"), &ana, order).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = post_empty(&app, &format!("{COPA}/start"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    for (sql, name) in [
        (
            format!(
                "update participants set dropped_at = now() where user_id = {}",
                p[1].id
            ),
            "participants_dropped_teamless",
        ),
        (
            format!(
                "update participants set dropped_by = {} where user_id = {}",
                ana.id, p[1].id
            ),
            "participants_dropped_by_requires_dropped",
        ),
    ] {
        assert_eq!(rejected(exec(&db, &sql).await), rule(CHECK, name), "{sql}");
    }
    exec(&db, &drop(&p[1])).await.unwrap();
    // Quem saiu não volta a um time.
    let back = format!(
        "update participants set team_id = {} where user_id = {}",
        teams[0], p[1].id
    );
    assert_eq!(
        rejected(exec(&db, &back).await),
        rule(CHECK, "participants_dropped_teamless")
    );
}

#[tokio::test]
async fn only_a_withdrawn_team_is_left_without_players() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = crate::matches::players(&app, &db, &ana, 4).await;
    let teams = started(
        &app,
        &ana,
        tdm(2, json!({})),
        2,
        &[&p[0], &p[1], &p[2], &p[3]],
    )
    .await;
    let empty =
        |team: i64| format!("update participants set team_id = null where team_id = {team}");
    // O time que não desistiu tem o capitão entre os jogadores.
    assert_eq!(
        rejected(exec(&db, &empty(teams[0])).await),
        rule(CHECK, "teams_captain_member")
    );
    // O desistido fica sem ninguém, com o último capitão, que pode ser
    // capitão de outro time.
    exec(
        &db,
        &format!(
            "update participants set team_id = null where user_id = {}",
            p[3].id
        ),
    )
    .await
    .unwrap();
    let withdraw_and_empty = format!(
        "with w as (update teams set withdrawn_at = now() where id = {0})
         update participants set team_id = case user_id when {2} then {1} end
         where team_id = {0}",
        teams[0], teams[1], p[0].id
    );
    exec(&db, &withdraw_and_empty).await.unwrap();
    let captain = format!(
        "update teams set captain = {} where id = {}",
        p[0].id, teams[1]
    );
    exec(&db, &captain).await.unwrap();
    // Entre os que não desistiram, capitão de um time só.
    assert_eq!(
        count(
            &db,
            &format!("select count(*) from teams where captain = {}", p[0].id)
        )
        .await,
        2
    );
}
