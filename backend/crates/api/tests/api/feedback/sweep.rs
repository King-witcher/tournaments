//! A rotina diária: os uploads nunca usados saem em um dia, a contagem das
//! horas passadas sai e a fila esvazia apagando do bucket.

use api::feedback;
use axum::http::StatusCode;
use chrono::{Duration, Utc};
use serde_json::json;

use super::*;
use crate::common::*;
use crate::screenshots::app_with_bucket;

#[tokio::test]
async fn abandoned_uploads_and_deleted_images_leave_the_bucket() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, state, s3) = app_with_bucket(&db).await;
    let ana = user(&db, "Ana").await;
    let root = superadmin(&db, "Root").await;
    let kept = uploaded(&app, &ana).await;
    let id = send(&app, &ana, json!({ "images": [kept] })).await;
    let gone = uploaded(&app, &ana).await;
    let other = send(&app, &ana, json!({ "images": [gone] })).await;
    uploaded(&app, &ana).await;
    let (status, _) = delete(&app, &format!("/admin/feedback/{other}"), &root).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let storage = state.storage.as_ref().unwrap();

    // Antes de a URL de upload vencer, o objeto fica.
    let soon = feedback::sweep(&db, storage, Utc::now()).await.unwrap();
    assert_eq!((soon.abandoned, soon.deleted, soon.drained), (0, 0, true));
    assert_eq!(s3.keys().len(), 3);

    let later = feedback::sweep(&db, storage, Utc::now() + Duration::hours(25))
        .await
        .unwrap();
    assert_eq!(
        (later.abandoned, later.deleted, later.drained),
        (1, 2, true)
    );
    assert_eq!(s3.keys().len(), 1);
    assert!(queued(&db).await.is_empty());
    assert_eq!(
        detail(&app, &root, id).await["images"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let counts: i64 = sqlx::query_scalar("select count(*) from feedback_upload_counts")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(counts, 0);
}
