//! Testes de `feedback`: mandar (texto, contexto, imagens pelo bucket falso e
//! os limites, em `sending`), tratar na administração (lista, detalhe,
//! estado, nota, assumir, excluir, em `triage`) e a rotina diária (`sweep`).
//! As regras do banco ficam em `schema::feedback`.

mod sending;
mod sweep;
mod triage;

use axum::{Router, http::StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::common::*;

/// Usuário com sessão marcado como superadmin (só por SQL, como em produção).
pub async fn superadmin(db: &PgPool, name: &str) -> User {
    let who = user(db, name).await;
    sqlx::query!(
        "update users set is_superadmin = true where id = $1",
        who.id
    )
    .execute(db)
    .await
    .unwrap();
    who
}

/// O corpo do envio, com `changes` por cima.
pub fn body(changes: Value) -> Value {
    with(
        json!({
            "title": "Enviar não responde",
            "message": "O botão de enviar não responde.",
            "path": "/pt/me",
            "locale": "pt",
            "viewport_width": 1440,
            "viewport_height": 900,
            "theme": "dark",
        }),
        changes,
    )
}

/// Manda o feedback e confere o 201; devolve o id.
pub async fn send(app: &Router, who: &User, changes: Value) -> i64 {
    let (status, sent) = post(app, "/feedback", who, body(changes)).await;
    assert_eq!(status, StatusCode::CREATED, "{sent}");
    sent["id"].as_i64().unwrap()
}

/// Pede a URL de um upload de `size` bytes.
pub async fn request_upload(app: &Router, who: &User, size: usize) -> (StatusCode, Value) {
    let body = json!({ "content_type": "image/webp", "size": size });
    post(app, "/feedback/uploads", who, body).await
}

/// Pede a URL e manda um WebP de 1000 bytes ao bucket; devolve o `id`.
pub async fn uploaded(app: &Router, who: &User) -> i64 {
    let (status, upload) = request_upload(app, who, 1000).await;
    assert_eq!(status, StatusCode::CREATED, "{upload}");
    let sent = crate::screenshots::put_to_bucket(&upload, "image/webp", vec![7; 1000]).await;
    assert_eq!(sent, StatusCode::OK);
    upload["id"].as_i64().unwrap()
}

/// O detalhe do feedback como o superadmin vê.
pub async fn detail(app: &Router, admin: &User, id: i64) -> Value {
    let (status, body) = get(app, &format!("/admin/feedback/{id}"), admin).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

/// Nomes de objeto na fila de exclusão, na ordem de bytes.
pub async fn queued(db: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        r#"select object_key from feedback_image_deletions order by object_key collate "C""#,
    )
    .fetch_all(db)
    .await
    .unwrap()
}
