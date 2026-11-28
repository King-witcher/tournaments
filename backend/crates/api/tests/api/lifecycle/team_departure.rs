//! O próprio jogador sai do time no TDM em andamento: sai também do torneio,
//! o time segue desfalcado, a capitania passa adiante, e a organização e os
//! colegas recebem o aviso.

use axum::{Router, http::StatusCode};
use serde_json::{Value, json};

use crate::common::*;
use crate::matches::{COPA, players};
use crate::realtime::{clear, ids, notices, outbox};
use crate::teams::{formation, formed, rosters, started, tdm, team_of};

async fn leave(app: &Router, who: &User) -> (StatusCode, Value) {
    post_empty(app, &format!("{COPA}/team-departure"), who).await
}

/// A situação de `who` no `copa` em "Seus torneios".
async fn situation(app: &Router, who: &User) -> Value {
    let (status, body) = get(app, &format!("{COPA}/mine"), who).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["situation"].clone()
}

#[tokio::test]
async fn a_player_leaves_the_team_and_the_tournament() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let olga = organizer(&app, &db, &ana, "Olga").await;
    let p = players(&app, &db, &ana, 9).await;
    let who: Vec<&User> = p.iter().collect();
    // P1, P4 e P7 são os capitães; o terceiro time espera a final.
    let teams = started(&app, &ana, tdm(3, json!({})), 3, &who).await;
    clear(&db).await;

    // P2 sai: fica fora do torneio, e o time segue com P1 e P3.
    let (status, body) = leave(&app, &p[1]).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let f = formation(&app, &ana).await;
    assert_eq!(rosters(&f)[0], [p[0].id, p[2].id]);
    assert_eq!(f["dropped"][0]["user_id"], p[1].id, "{f}");
    assert_eq!(situation(&app, &p[1]).await, "dropped");
    let tournament = "Copa de Outubro";
    assert_eq!(
        notices(&outbox(&db).await),
        [
            // O time fica desfalcado: a organização é avisada (`teams::lineup`).
            (
                "team.shorthanded".to_owned(),
                ids(&[&ana, &olga]),
                json!({ "tournament": tournament, "team": "P1", "team_id": teams[0] })
            ),
            (
                "tournament.player_left_team".to_owned(),
                ids(&[&ana, &olga]),
                json!({ "tournament": tournament, "team": "P1", "player": "P2" })
            ),
            (
                "team.teammate_left".to_owned(),
                ids(&[&p[0], &p[2]]),
                json!({ "tournament": tournament, "player": "P2" })
            ),
        ]
    );
    let paths: Vec<Value> = outbox(&db)
        .await
        .into_iter()
        .filter(|e| e["kind"] == "notice")
        .map(|e| e["notice"]["path"].clone())
        .collect();
    assert_eq!(paths, ["/quake-br/copa/teams"; 3]);
    assert_eq!(
        leave(&app, &p[1]).await,
        (StatusCode::CONFLICT, err("participant.not_in_bracket"))
    );

    // O capitão também sai, e a capitania passa a P3, o último do time na
    // comunidade, que não sai assim: o caso é a desistência.
    let (status, body) = leave(&app, &p[0]).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let f = formation(&app, &ana).await;
    assert_eq!(team_of(&f, &p[2]).unwrap()["captain"], p[2].id);
    assert_eq!(rosters(&f)[0], [p[2].id]);
    assert_eq!(
        leave(&app, &p[2]).await,
        (StatusCode::CONFLICT, err("team.last_active_player"))
    );

    // Time que desistiu não perde jogador assim.
    let uri = format!("{COPA}/teams/{}/withdrawal", teams[2]);
    let (status, body) = post_empty(&app, &uri, &ana).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    assert_eq!(
        leave(&app, &p[7]).await,
        (StatusCode::CONFLICT, err("team.withdrawn"))
    );
}

#[tokio::test]
async fn only_in_a_tdm_in_progress() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 4).await;
    let who: Vec<&User> = p.iter().collect();
    formed(&app, &ana, tdm(2, json!({})), 2, &who).await;
    assert_eq!(
        leave(&app, &p[1]).await,
        (StatusCode::CONFLICT, err("tournament.not_in_progress"))
    );
}
