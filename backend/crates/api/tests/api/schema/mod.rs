//! Regras do banco para o schema inteiro, gravando o estado inválido direto
//! por SQL: o que cada exclusão apaga ou recusa (`deletion`), o owner de cada
//! tenant (`owner`), o membro inativo (`inactive`), a desistência e o W.O.
//! automático (`withdrawal`), a coerência e a forma dos dados (`checks`), o
//! tempo real (`realtime`: outbox, inscrições de push), o rating (`ratings`:
//! forma, marcas de desatualizado, exclusão), a exclusão agendada de conta e
//! de comunidade (`scheduled_deletion`), os avisos no Discord (`discord`), o
//! veto (`veto`: histórico, pool de mapas), os screenshots (`screenshots`), o
//! logo, a capa e as imagens das regras no bucket público (`images`) e os times (`teams`: o time de um jogador do duelo, capitão, escalação de
//! cada mapa), os pareamentos do suíço (`pairings`), os empates do fim da fase (`ties`), os chamados (`tickets`) e o TDM (`tdm`: modo e
//! tamanho, formação, substituto, escolha simultânea), as travas que fazem
//! as contagens valerem com transações simultâneas (`locks`). As de resultados e
//! histórico ficam em `matches::schema`; as do registro de auditoria, em `audit`;
//! as do rastro que sobrevive à exclusão de conta, em `trace`.

mod audit;
mod checks;
mod deletion;
mod discord;
mod feedback;
mod images;
mod inactive;
mod locks;
mod owner;
mod pairings;
mod ratings;
mod realtime;
mod scheduled_deletion;
mod screenshots;
mod stages;
mod tdm;
mod teams;
mod tickets;
mod ties;
mod trace;
mod veto;
mod withdrawal;

use axum::{Router, http::StatusCode};
use serde_json::json;
use sqlx::PgPool;

use crate::common::*;
use crate::matches::{COPA, confirm, contest, copa, report, set_game, single};

pub const CHECK: &str = "23514";
pub const FOREIGN_KEY: &str = "23503";
pub const UNIQUE: &str = "23505";
pub const NOT_NULL: &str = "23502";
/// Um token de link de convite bem formado, para quem insere direto por SQL.
pub const INVITE_TOKEN: &str = "7Fq2xKpR9mWbTnVc3hJdYe";

/// Código do Postgres e nome da regra do erro (ex.: `("23503",
/// "users_owner_delete")`).
pub fn rejected<T: std::fmt::Debug>(result: Result<T, sqlx::Error>) -> (String, String) {
    let err = result.expect_err("o banco devia recusar");
    let db = err
        .as_database_error()
        .unwrap_or_else(|| panic!("não é erro do banco: {err}"));
    (
        db.code().map(|c| c.into_owned()).unwrap_or_default(),
        db.constraint().unwrap_or_default().to_owned(),
    )
}

/// `rejected` esperado: código e nome da regra.
pub fn rule(code: &str, name: &str) -> (String, String) {
    (code.to_owned(), name.to_owned())
}

pub async fn exec(db: &PgPool, sql: &str) -> Result<u64, sqlx::Error> {
    let sql = sqlx::AssertSqlSafe(sql.to_owned());
    Ok(sqlx::query(sql).execute(db).await?.rows_affected())
}

/// Resultado de um `select count(*)`.
pub async fn count(db: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql.to_owned()))
        .fetch_one(db)
        .await
        .unwrap()
}

/// `quake-br` com um torneio encerrado e tudo o que pode haver dentro dele.
pub struct Cup {
    pub app: Router,
    /// Owner.
    pub ana: User,
    /// Player sem inscrição.
    pub bia: User,
    /// Organizer: criou um convite do tenant e o link de inscrição, inscreveu
    /// `p1`, marcou o check-in dele e resolveu o mapa 3 da final.
    pub olga: User,
    /// Entrou pelo convite da Olga.
    pub ze: User,
    /// Os finalistas: `p1` (seed 1, inscrito pela Olga) venceu `p2` (seed 2,
    /// inscrito pelo link) por 2 x 1, mapa a mapa.
    pub p1: User,
    pub p2: User,
    pub tenant: i64,
    pub tournament: i64,
}

/// Monta o `Cup`: final única em md3, com o mapa 3 contestado e resolvido
/// pela organizadora.
pub async fn finished_cup(db: &PgPool) -> Cup {
    let (app, ana, bia) = quake_br(db).await;
    let olga = member(&app, db, &ana, "Olga").await;
    let uri = format!("/tenants/quake-br/members/{}/role", olga.id);
    let (status, body) = put(&app, &uri, &ana, json!({ "role": "organizer" })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let ze = user(db, "Zé").await;
    join(&app, &ze, &invite(&app, &olga, "quake-br").await).await;
    let p1 = member(&app, db, &ana, "P1").await;

    create_tournament(&app, &ana, copa(single(3, 3))).await;
    publish(&app, &ana, "copa").await;
    let (status, body) = put(
        &app,
        &format!("{COPA}/translations/es"),
        &ana,
        json!({ "name": "Copa de Octubre" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = post(
        &app,
        &format!("{COPA}/participants"),
        &olga,
        json!({ "user_id": p1.id }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let (status, link) = get(&app, &format!("{COPA}/invite"), &olga).await;
    assert_eq!(status, StatusCode::OK, "{link}");
    let p2 = user(db, "P2").await;
    join(&app, &p2, link["token"].as_str().unwrap()).await;
    // Check-in marcado pela organizadora (este torneio não tem janela, mas a
    // coluna vale igual).
    sqlx::query(
        "update participants set checked_in_at = now(), checked_in_by = $1 where user_id = $2",
    )
    .bind(olga.id)
    .bind(p1.id)
    .execute(db)
    .await
    .unwrap();

    let (status, body) = seed(&app, &ana, "copa", &[&p1, &p2]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = post_empty(&app, &format!("{COPA}/start"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let game = |map: &str, a: u16, b: u16| json!({ "map": map, "a_frags": a, "b_frags": b });
    let ok = |(status, body): (StatusCode, serde_json::Value)| {
        assert_eq!(status, StatusCode::OK, "{body}");
    };
    ok(report(&app, &p1, "wb-1-1", 1, game("awoken", 20, 10)).await);
    ok(confirm(&app, &p2, "wb-1-1", 1).await);
    ok(report(&app, &p2, "wb-1-1", 2, game("vestibule-of-exile", 5, 10)).await);
    ok(confirm(&app, &p1, "wb-1-1", 2).await);
    let third = game("insomnia", 30, 2);
    ok(report(&app, &p1, "wb-1-1", 3, third.clone()).await);
    ok(contest(&app, &p2, "wb-1-1", 3, "foi meu").await);
    ok(set_game(&app, &olga, "wb-1-1", 3, third, Some("conferido")).await);

    let t = sqlx::query!("select tenant_id, id, status from tournaments where slug = 'copa'")
        .fetch_one(db)
        .await
        .unwrap();
    assert_eq!(t.status, "finished");
    assert_eq!(count(db, "select count(*) from match_games").await, 3);
    assert_eq!(count(db, "select count(*) from match_events").await, 8);
    Cup {
        app,
        ana,
        bia,
        olga,
        ze,
        p1,
        p2,
        tenant: t.tenant_id,
        tournament: t.id,
    }
}
