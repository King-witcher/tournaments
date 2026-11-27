//! Travas: as regras que contam outras linhas (vagas, tamanho do time, quem
//! sai inscrito) valem com duas transações ao mesmo tempo, porque a escrita
//! trava o torneio e a outra espera o commit para contar.

use std::time::Duration;

use super::*;
use crate::common::*;
use crate::teams::{formed, tdm};

/// Espera alguma sessão deste banco parar numa trava.
async fn someone_waits(db: &PgPool) {
    for _ in 0..100 {
        let sql = "select count(*) from pg_stat_activity
                   where datname = current_database() and wait_event_type = 'Lock'";
        if count(db, sql).await > 0 {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("a segunda transação não esperou a trava");
}

/// `sql` numa transação à parte, que fica aberta até o `commit`.
async fn open(db: &PgPool, sql: &str) -> sqlx::Transaction<'static, sqlx::Postgres> {
    let mut tx = db.begin().await.unwrap();
    sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()))
        .execute(&mut *tx)
        .await
        .unwrap();
    tx
}

/// `sql` em outra conexão, que deve esperar a trava de `first`; depois do
/// commit de `first`, o resultado dela.
async fn after(
    db: &PgPool,
    first: sqlx::Transaction<'_, sqlx::Postgres>,
    sql: &str,
) -> Result<u64, sqlx::Error> {
    let second = tokio::spawn({
        let (db, sql) = (db.clone(), sql.to_owned());
        async move { exec(&db, &sql).await }
    });
    someone_waits(db).await;
    first.commit().await.unwrap();
    second.await.unwrap()
}

fn enter(user: &User, tournament: &str) -> String {
    format!(
        "insert into participants (tenant_id, tournament_id, user_id)
         select tenant_id, id, {} from tournaments where slug = '{tournament}'",
        user.id
    )
}

#[tokio::test]
async fn the_last_spot_goes_to_one_of_two_simultaneous_entries() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    let cleo = member(&app, &db, &ana, "Cleo").await;
    let dani = member(&app, &db, &ana, "Dani").await;
    create_tournament(
        &app,
        &ana,
        with(duel("copa"), json!({ "max_participants": 3 })),
    )
    .await;
    publish(&app, &ana, "copa").await;
    register(&app, "copa", &[&ana, &bia]).await;

    let first = open(&db, &enter(&cleo, "copa")).await;
    assert_eq!(
        rejected(after(&db, first, &enter(&dani, "copa")).await),
        rule(CHECK, "participants_capacity")
    );
}

#[tokio::test]
async fn leaving_waits_for_a_simultaneous_entry() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    create_tournament(&app, &ana, duel("aberta")).await;
    publish(&app, &ana, "aberta").await;

    let entry = open(&db, &enter(&bia, "aberta")).await;
    let leave = format!(
        "update tenant_members set left_at = now() where user_id = {}",
        bia.id
    );
    assert_eq!(
        rejected(after(&db, entry, &leave).await),
        rule(CHECK, "tenant_members_left_registered")
    );
}

#[tokio::test]
async fn the_last_place_in_a_team_goes_to_one_of_two_simultaneous_moves() {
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
    // Uma vaga no primeiro time, que fica só com o capitão.
    exec(
        &db,
        &format!(
            "update participants set team_id = null where user_id = {}",
            p[1].id
        ),
    )
    .await
    .unwrap();
    let to_first = |user: &User| {
        format!(
            "update participants set team_id = {} where user_id = {}",
            teams[0], user.id
        )
    };

    let first = open(&db, &to_first(&p[4])).await;
    assert_eq!(
        rejected(after(&db, first, &to_first(&p[1])).await),
        rule(CHECK, "teams_tdm_size")
    );
}
