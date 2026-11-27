//! Chamados: a forma e os estados do chamado (título, série, assumido,
//! fechado, quem assume é da organização, o que não muda), a mensagem só em
//! chamado aberto e com o autor certo, as imagens na pasta do torneio, numa
//! mensagem de quem enviou e até 4 por mensagem; a conta excluída só some dos
//! nomes; e o torneio excluído leva tudo, com as imagens na fila de exclusão.

use sqlx::PgPool;

use super::*;
use crate::common::*;

/// `quake-br` com o torneio `copa` publicado: o tenant, o torneio, a owner Ana
/// e a player Bia.
async fn published(db: &PgPool) -> (i64, i64, i64, i64) {
    let (app, ana, bia) = quake_br(db).await;
    create_tournament(&app, &ana, duel("copa")).await;
    publish(&app, &ana, "copa").await;
    let (tenant, tournament): (i64, i64) = sqlx::query_as("select tenant_id, id from tournaments")
        .fetch_one(db)
        .await
        .unwrap();
    (tenant, tournament, ana.id, bia.id)
}

const TOKEN: &str = "abcdefghijkmnopqrstuvw";

fn ticket(tenant: i64, tournament: i64, number: i32, author: i64, extra: &str) -> String {
    let (columns, values) = extra.split_once('|').unwrap_or(("", ""));
    format!(
        "insert into tickets (tenant_id, tournament_id, number, title, author_id{columns})
         values ({tenant}, {tournament}, {number}, 'Lag', {author}{values})"
    )
}

fn message(tenant: i64, author: i64, by_author: bool) -> String {
    format!(
        "insert into ticket_messages (tenant_id, ticket_id, author_id, by_author, body)
         select {tenant}, id, {author}, {by_author}, 'Oi' from tickets"
    )
}

fn image(tenant: i64, tournament: i64, object: &str, by: i64, message: &str) -> String {
    let attached = if message == "null" { "null" } else { "now()" };
    format!(
        "insert into ticket_images (tenant_id, tournament_id, message_id, object_key, content_type,
             size, uploaded_by, upload_expires_at, attached_at)
         values ({tenant}, {tournament}, {message}, '{object}', 'image/webp', 100, {by},
                 now() + interval '10 minutes', {attached})"
    )
}

fn object(i: usize) -> String {
    format!(
        "tickets/quake-br/copa/{}{}.webp",
        &TOKEN[..21],
        char::from(b'1' + i as u8)
    )
}

#[tokio::test]
async fn a_ticket_keeps_its_shape_and_states() {
    let (db, _lease) = crate::db::test_db().await;
    let (te, t, ana, bia) = published(&db).await;
    for title in ["' Lag'", "''", "repeat('a', 121)"] {
        let sql = format!(
            "insert into tickets (tenant_id, tournament_id, number, title, author_id)
             values ({te}, {t}, 1, {title}, {bia})"
        );
        assert_eq!(
            rejected(exec(&db, &sql).await),
            rule(CHECK, "tickets_title"),
            "{title}"
        );
    }
    for extra in [
        ", match_stage|, 1",
        ", match_key|, 'wb-1-1'",
        ", match_stage, match_key|, 0, 'wb-1-1'",
    ] {
        let sql = ticket(te, t, 1, bia, extra);
        assert_eq!(
            rejected(exec(&db, &sql).await),
            rule(CHECK, "tickets_match"),
            "{extra}"
        );
    }
    let bad_key = ticket(te, t, 1, bia, ", match_stage, match_key|, 1, 'xx-1-1'");
    assert_eq!(rejected(exec(&db, &bad_key).await).0, CHECK);
    let bad_status = ticket(te, t, 1, bia, ", status|, 'pending'");
    assert_eq!(rejected(exec(&db, &bad_status).await).0, CHECK);
    let no_date = ticket(te, t, 1, bia, &format!(", assignee_id|, {ana}"));
    assert_eq!(
        rejected(exec(&db, &no_date).await),
        rule(CHECK, "tickets_assigned")
    );
    let closed = ticket(te, t, 1, bia, ", status|, 'closed'");
    assert_eq!(
        rejected(exec(&db, &closed).await),
        rule(CHECK, "tickets_closed")
    );
    let who_closed = ticket(te, t, 1, bia, &format!(", closed_by|, {ana}"));
    assert_eq!(
        rejected(exec(&db, &who_closed).await),
        rule(CHECK, "tickets_closed")
    );
    // Quem assume é da organização.
    let player = ticket(
        te,
        t,
        1,
        ana,
        &format!(", assignee_id, assigned_at|, {bia}, now()"),
    );
    assert_eq!(
        rejected(exec(&db, &player).await),
        rule(CHECK, "tickets_assignee_staff")
    );

    exec(&db, &ticket(te, t, 1, bia, "")).await.unwrap();
    let duplicate = ticket(te, t, 1, ana, "");
    assert_eq!(
        rejected(exec(&db, &duplicate).await),
        rule(UNIQUE, "tickets_tournament_id_number_key")
    );
    for change in [
        "title = 'Outro'",
        "number = 2",
        &format!("author_id = {ana}"),
    ] {
        let sql = format!("update tickets set {change}");
        assert_eq!(
            rejected(exec(&db, &sql).await),
            rule(CHECK, "tickets_immutable"),
            "{change}"
        );
    }
    exec(
        &db,
        &format!("update tickets set assignee_id = {ana}, assigned_at = now()"),
    )
    .await
    .unwrap();
    exec(
        &db,
        &format!("update tickets set status = 'closed', closed_by = {bia}, closed_at = now()"),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn messages_go_only_to_open_tickets_with_the_right_author() {
    let (db, _lease) = crate::db::test_db().await;
    let (te, t, ana, bia) = published(&db).await;
    exec(&db, &ticket(te, t, 1, bia, "")).await.unwrap();
    assert_eq!(
        rejected(exec(&db, &message(te, ana, true)).await),
        rule(CHECK, "ticket_messages_by_author")
    );
    assert_eq!(
        rejected(exec(&db, &message(te, bia, false)).await),
        rule(CHECK, "ticket_messages_by_author")
    );
    let blank = message(te, bia, true).replace("'Oi'", "' Oi'");
    assert_eq!(
        rejected(exec(&db, &blank).await),
        rule(CHECK, "ticket_messages_body")
    );
    exec(&db, &message(te, bia, true)).await.unwrap();
    exec(&db, &message(te, ana, false)).await.unwrap();
    assert_eq!(
        rejected(exec(&db, "update ticket_messages set body = 'Outro'").await),
        rule(CHECK, "ticket_messages_immutable")
    );
    exec(
        &db,
        &format!("update tickets set status = 'closed', closed_by = {ana}, closed_at = now()"),
    )
    .await
    .unwrap();
    assert_eq!(
        rejected(exec(&db, &message(te, bia, true)).await),
        rule(CHECK, "ticket_messages_open")
    );
}

#[tokio::test]
async fn images_stay_in_their_folder_and_message() {
    let (db, _lease) = crate::db::test_db().await;
    let (te, t, ana, bia) = published(&db).await;
    exec(&db, &ticket(te, t, 1, bia, "")).await.unwrap();
    exec(&db, &message(te, bia, true)).await.unwrap();
    let mine: i64 = count(&db, "select id from ticket_messages").await;
    let msg = mine.to_string();

    for bad in [
        "tickets/quake-br/liga/abcdefghijkmnopqrstuvw.webp".to_owned(),
        "tickets/quake-br/copa/curto.webp".to_owned(),
        format!("outro/{}", object(0)),
    ] {
        assert_eq!(
            rejected(exec(&db, &image(te, t, &bad, bia, "null")).await),
            rule(CHECK, "ticket_images_object_key"),
            "{bad}"
        );
    }
    let jpg = object(0).replace(".webp", ".jpg");
    assert_eq!(
        rejected(exec(&db, &image(te, t, &jpg, bia, "null")).await),
        rule(CHECK, "ticket_images_extension")
    );
    let half = image(te, t, &object(0), bia, "null").replace(
        "now() + interval '10 minutes', null",
        "now() + interval '10 minutes', now()",
    );
    assert_eq!(
        rejected(exec(&db, &half).await),
        rule(CHECK, "ticket_images_attached")
    );
    // Na mensagem de outra pessoa, não.
    assert_eq!(
        rejected(exec(&db, &image(te, t, &object(0), ana, &msg)).await),
        rule(CHECK, "ticket_images_message")
    );
    for i in 0..4 {
        exec(&db, &image(te, t, &object(i), bia, &msg))
            .await
            .unwrap();
    }
    assert_eq!(
        rejected(exec(&db, &image(te, t, &object(4), bia, &msg)).await),
        rule(CHECK, "ticket_images_limit")
    );
    exec(&db, &image(te, t, &object(5), bia, "null"))
        .await
        .unwrap();
    for change in ["message_id = null, attached_at = null", "size = 5"] {
        let sql = format!("update ticket_images set {change} where message_id is not null");
        assert_eq!(
            rejected(exec(&db, &sql).await),
            rule(CHECK, "ticket_images_immutable")
        );
    }
}

#[tokio::test]
async fn a_deleted_account_leaves_the_ticket_and_the_tournament_takes_it_all() {
    let (db, _lease) = crate::db::test_db().await;
    let (te, t, ana, bia) = published(&db).await;
    exec(&db, &ticket(te, t, 1, bia, "")).await.unwrap();
    exec(&db, &message(te, bia, true)).await.unwrap();
    let msg = count(&db, "select id from ticket_messages")
        .await
        .to_string();
    exec(&db, &image(te, t, &object(0), bia, &msg))
        .await
        .unwrap();
    exec(&db, &image(te, t, &object(1), bia, "null"))
        .await
        .unwrap();
    exec(
        &db,
        &format!("insert into ticket_numbers values ({te}, {t}, 1)"),
    )
    .await
    .unwrap();
    exec(
        &db,
        &format!("update tickets set assignee_id = {ana}, assigned_at = now()"),
    )
    .await
    .unwrap();

    exec(
        &db,
        &format!("delete from tenant_members where user_id = {bia}"),
    )
    .await
    .unwrap();
    assert_eq!(
        count(&db, "select count(*) from tickets where author_id is null").await,
        1
    );
    assert_eq!(
        count(
            &db,
            "select count(*) from ticket_messages where author_id is null and by_author"
        )
        .await,
        1
    );
    assert_eq!(
        count(
            &db,
            "select count(*) from ticket_images where uploaded_by is null"
        )
        .await,
        2
    );

    exec(&db, &format!("delete from tournaments where id = {t}"))
        .await
        .unwrap();
    for table in [
        "tickets",
        "ticket_messages",
        "ticket_images",
        "ticket_numbers",
    ] {
        assert_eq!(
            count(&db, &format!("select count(*) from {table}")).await,
            0,
            "{table}"
        );
    }
    assert_eq!(
        count(&db, "select count(*) from ticket_image_deletions").await,
        2
    );
}
