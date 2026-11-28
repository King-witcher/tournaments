//! Regras do banco do rastro que sobrevive à exclusão de conta: o registro
//! selado e o do upload não mudam (o do upload só ganha a saída, uma vez), a
//! forma de cada upload, a saída marcada pelas quatro filas do bucket e o
//! rastro que fica mesmo com a linha da conta apagada.

use super::*;

const KEY: &str = "avatars/abcdefghijkmnopqrstuvw.jpg";

async fn insert_upload(db: &PgPool, user: i64, kind: &str, key: &str) -> Result<u64, sqlx::Error> {
    exec(
        db,
        &format!(
            "insert into upload_records (user_id, kind, object_key, content_type, size)
             values ({user}, '{kind}', '{key}', 'image/jpeg', 10)"
        ),
    )
    .await
}

#[tokio::test]
async fn the_trace_does_not_change() {
    let (db, _lease) = crate::db::test_db().await;
    let ana = user(&db, "Ana").await;
    exec(
        &db,
        &format!(
            "insert into deleted_accounts
                 (user_id, display_name, identities, had_password, nicknames, account_created_at,
                  keep_until)
             values ({}, 'Ana', '[]', false, '[]', now(), now() + interval '1 year')",
            ana.id
        ),
    )
    .await
    .unwrap();
    assert_eq!(
        rejected(exec(&db, "update deleted_accounts set email = 'a@b.com'").await),
        rule(CHECK, "deleted_accounts_immutable")
    );
    insert_upload(&db, ana.id, "avatar", KEY).await.unwrap();
    assert_eq!(
        rejected(exec(&db, "update upload_records set size = 20").await),
        rule(CHECK, "upload_records_immutable")
    );
    exec(&db, "update upload_records set released_at = now()")
        .await
        .unwrap();
    assert_eq!(
        rejected(
            exec(
                &db,
                "update upload_records set released_at = now() + interval '1 day'"
            )
            .await
        ),
        rule(CHECK, "upload_records_immutable")
    );
    // A conta apagada de vez (o que só um SQL faz) não leva o rastro.
    exec(&db, &format!("delete from users where id = {}", ana.id))
        .await
        .unwrap();
    let left = count(
        &db,
        "select (select count(*) from deleted_accounts) + (select count(*) from upload_records)",
    )
    .await;
    assert_eq!(left, 2);
}

#[tokio::test]
async fn each_upload_has_its_place() {
    let (db, _lease) = crate::db::test_db().await;
    let ana = user(&db, "Ana").await.id;
    assert_eq!(
        rejected(insert_upload(&db, ana, "selfie", KEY).await),
        rule(CHECK, "upload_records_kind")
    );
    // Logo sem comunidade, screenshot sem torneio.
    assert_eq!(
        rejected(insert_upload(&db, ana, "logo", KEY).await),
        rule(CHECK, "upload_records_scope")
    );
    assert_eq!(
        rejected(
            exec(
                &db,
                &format!(
                    "insert into upload_records
                         (user_id, kind, object_key, content_type, size, tenant_id, tenant_slug)
                     values ({ana}, 'screenshot', 'x', 'image/webp', 10, 1, 'quake-br')"
                ),
            )
            .await
        ),
        rule(CHECK, "upload_records_scope")
    );
    assert_eq!(
        rejected(
            exec(
                &db,
                &format!(
                    "insert into upload_records
                         (user_id, kind, object_key, content_type, size, tenant_id)
                     values ({ana}, 'feedback', 'x', 'image/webp', 10, 1)"
                ),
            )
            .await
        ),
        rule(CHECK, "upload_records_tenant_labeled")
    );
    assert_eq!(
        rejected(
            exec(
                &db,
                &format!(
                    "insert into legal_holds (user_id, held_until, reason)
                     values ({ana}, now() - interval '1 day', 'ofício')"
                ),
            )
            .await
        ),
        rule(CHECK, "legal_holds_held_until")
    );
}

#[tokio::test]
async fn every_bucket_queue_marks_the_release() {
    let (db, _lease) = crate::db::test_db().await;
    let ana = user(&db, "Ana").await.id;
    let keys = [
        ("image_deletions", KEY),
        (
            "screenshot_deletions",
            "screenshots/quake-br/copa/wb-1-1/mapa-1-abcdefghijkmnopqrstuvw.webp",
        ),
        (
            "ticket_image_deletions",
            "tickets/quake-br/copa/abcdefghijkmnopqrstuvw.webp",
        ),
        (
            "feedback_image_deletions",
            "feedback/abcdefghijkmnopqrstuvw.webp",
        ),
    ];
    for (queue, key) in keys {
        insert_upload(&db, ana, "feedback", key).await.unwrap();
        exec(
            &db,
            &format!("insert into {queue} (object_key, upload_expires_at) values ('{key}', now())"),
        )
        .await
        .unwrap();
        let released = count(
            &db,
            &format!(
                "select count(*) from upload_records
                 where object_key = '{key}' and released_at is not null"
            ),
        )
        .await;
        assert_eq!(released, 1, "{queue}");
    }
}
