//! Testes de `tickets`: abrir, ver e responder (`conversation`), quem vê
//! (`access`), assumir, fechar e reabrir (`status`), os avisos e as
//! pendências da organização (`notices`), os limites (`limits`) e as imagens
//! com o bucket falso e a rotina diária (`images`). As regras do banco ficam em
//! `schema::tickets`.

mod access;
mod conversation;
mod images;
mod limits;
mod notices;
mod status;

use api::AppState;
use axum::{Router, http::StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::common::*;
use crate::matches::{copa, players, single, start};
use crate::screenshots::{FakeS3, app_with_bucket, put_to_bucket};

/// `quake-br` com bucket e a final `wb-1-1` em md1 entre `p1` e `p2`, já
/// iniciada; `ana` é a owner, `ori` organizer, e `bia` uma player que não
/// joga.
pub struct Desk {
    pub app: Router,
    pub state: AppState,
    pub s3: FakeS3,
    pub ana: User,
    pub ori: User,
    pub bia: User,
    pub p1: User,
    pub p2: User,
}

pub async fn desk(db: &PgPool) -> Desk {
    let (app, state, s3) = app_with_bucket(db).await;
    let ana = user(db, "Ana").await;
    create(&app, &ana, "quake-br").await;
    let ori = organizer(&app, db, &ana, "Ori").await;
    let bia = member(&app, db, &ana, "Bia").await;
    let mut p = players(&app, db, &ana, 2).await;
    let body = with(copa(single(1, 1)), json!({ "screenshots_required": false }));
    start(&app, &ana, body, &[&p[0], &p[1]]).await;
    let p2 = p.pop().unwrap();
    let p1 = p.pop().unwrap();
    Desk {
        app,
        state,
        s3,
        ana,
        ori,
        bia,
        p1,
        p2,
    }
}

pub const TICKETS: &str = "/tenants/quake-br/tournaments/copa/tickets";

pub fn ticket_uri(number: i64) -> String {
    format!("{TICKETS}/{number}")
}

/// Abre um chamado com `body` (título, descrição...).
pub async fn open_with(app: &Router, who: &User, body: Value) -> (StatusCode, Value) {
    post(app, TICKETS, who, body).await
}

/// Abre o chamado `title` e devolve o número.
pub async fn open(app: &Router, who: &User, title: &str) -> i64 {
    let body = json!({ "title": title, "body": "O que houve." });
    let (status, created) = open_with(app, who, body).await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    created["number"].as_i64().unwrap()
}

pub async fn reply(app: &Router, who: &User, number: i64, body: Value) -> (StatusCode, Value) {
    post(app, &format!("{}/messages", ticket_uri(number)), who, body).await
}

pub async fn say(app: &Router, who: &User, number: i64, text: &str) {
    let (status, body) = reply(app, who, number, json!({ "body": text })).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
}

pub async fn ticket(app: &Router, who: &User, number: i64) -> Value {
    let (status, body) = get(app, &ticket_uri(number), who).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

/// Os números da lista de quem vê, na ordem.
pub async fn listed(app: &Router, who: &User) -> Vec<i64> {
    let (status, body) = get(app, TICKETS, who).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["tickets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["number"].as_i64().unwrap())
        .collect()
}

pub async fn request_upload(app: &Router, who: &User, size: usize) -> (StatusCode, Value) {
    let body = json!({ "content_type": "image/webp", "size": size });
    post(app, &format!("{TICKETS}/uploads"), who, body).await
}

/// Pede a URL e manda um WebP de 1000 bytes ao bucket; devolve o id.
pub async fn uploaded(app: &Router, who: &User) -> i64 {
    let (status, upload) = request_upload(app, who, 1000).await;
    assert_eq!(status, StatusCode::CREATED, "{upload}");
    assert_eq!(
        put_to_bucket(&upload, "image/webp", vec![7; 1000]).await,
        StatusCode::OK
    );
    upload["id"].as_i64().unwrap()
}
