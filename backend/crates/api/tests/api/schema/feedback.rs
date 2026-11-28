//! Regras do feedback e das imagens dele no banco: a forma, a posição só no
//! anexado, a imagem que não muda nem troca de feedback, a fila de exclusão.

use super::*;

const KEY: &str = "feedback/7Fq2xKpR9mWbTnVc3hJdYe.webp";

async fn feedback(db: &PgPool) -> i64 {
    let ana = user(db, "Ana").await;
    sqlx::query_scalar(
        "insert into feedback (author_id, title, message, page_path, locale, user_agent, theme)
         values ($1, 't', 'x', '/', 'pt', '', 'light') returning id",
    )
    .bind(ana.id)
    .fetch_one(db)
    .await
    .unwrap()
}

async fn image(
    db: &PgPool,
    feedback: Option<i64>,
    position: Option<i16>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "insert into feedback_images
             (feedback_id, object_key, content_type, size, position, upload_expires_at)
         values ($1, $2, 'image/webp', 10, $3, now() + interval '10 minutes') returning id",
    )
    .bind(feedback)
    .bind(KEY)
    .bind(position)
    .fetch_one(db)
    .await
}

#[tokio::test]
async fn shape_of_the_feedback() {
    let (db, _lease) = crate::db::test_db().await;
    let id = feedback(&db).await;
    // Sem texto vale (só o título), e o resolvido é um estado.
    exec(
        &db,
        &format!("update feedback set message = null, status = 'resolved' where id = {id}"),
    )
    .await
    .unwrap();
    for (sql, name) in [
        (
            "update feedback set message = ' x' where id = $1",
            "feedback_message_check",
        ),
        (
            "update feedback set message = '' where id = $1",
            "feedback_message_check",
        ),
        (
            "update feedback set title = 't ' where id = $1",
            "feedback_title_check",
        ),
        (
            "update feedback set title = repeat('t', 121) where id = $1",
            "feedback_title_check",
        ),
        (
            "update feedback set status = 'done' where id = $1",
            "feedback_status_check",
        ),
        (
            "update feedback set page_path = 'x' where id = $1",
            "feedback_page_path_check",
        ),
        (
            "update feedback set note = '' where id = $1",
            "feedback_note_check",
        ),
        (
            "update feedback set theme = 'blue' where id = $1",
            "feedback_theme_check",
        ),
    ] {
        let result = sqlx::query(sql).bind(id).execute(&db).await;
        assert_eq!(rejected(result), rule(CHECK, name), "{sql}");
    }
}

#[tokio::test]
async fn an_image_keeps_its_object_and_its_feedback() {
    let (db, _lease) = crate::db::test_db().await;
    let id = feedback(&db).await;
    assert_eq!(
        rejected(image(&db, Some(id), None).await),
        rule(CHECK, "feedback_images_position")
    );
    let pending = image(&db, None, None).await.unwrap();
    exec(
        &db,
        &format!(
            "update feedback_images set feedback_id = {id}, position = 1 where id = {pending}"
        ),
    )
    .await
    .unwrap();
    let other = feedback(&db).await;
    for sql in [
        format!("update feedback_images set feedback_id = {other} where id = {pending}"),
        format!("update feedback_images set position = 2 where id = {pending}"),
        format!("update feedback_images set size = 11 where id = {pending}"),
    ] {
        assert_eq!(
            rejected(exec(&db, &sql).await),
            rule(CHECK, "feedback_images_immutable"),
            "{sql}"
        );
    }

    // Apagar o feedback leva a imagem, e o objeto vai para a fila.
    exec(&db, &format!("delete from feedback where id = {id}"))
        .await
        .unwrap();
    assert_eq!(count(&db, "select count(*) from feedback_images").await, 0);
    assert_eq!(
        count(
            &db,
            &format!("select count(*) from feedback_image_deletions where object_key = '{KEY}'")
        )
        .await,
        1
    );
}
