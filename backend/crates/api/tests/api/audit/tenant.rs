//! Registro de auditoria da comunidade (comunidade, membros, convite, Discord,
//! rating e as duas ações da administração): frente "tenant". Cada teste
//! confere pela leitura (`/tenants/{slug}/audit` ou `/admin/audit`) a ação, o
//! ator, o alvo e o que mudou.

use api::realtime;
use axum::http::StatusCode;
use chrono::{Duration, Utc};
use serde_json::{Value, json};

use super::{actions, recorded};
use crate::common::*;
use crate::feedback::{self, superadmin};
use crate::images;
use crate::matches::{copa, single, start};

/// O evento mais novo de `uri` (a página, do mais novo ao mais antigo).
async fn latest(app: &axum::Router, uri: &str, who: &User) -> Value {
    let (status, page) = get(app, uri, who).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    page["items"][0].clone()
}

/// Todas as linhas do registro como texto, para procurar o que nunca entra.
async fn rows(db: &sqlx::PgPool) -> Vec<String> {
    sqlx::query_scalar::<_, String>("select to_jsonb(audit_events)::text from audit_events")
        .fetch_all(db)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_community_settings_and_ownership() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let ana = user(&db, "Ana").await;
    let bia = user(&db, "Bia").await;
    let root = superadmin(&db, "Root").await;
    create(&app, &ana, "quake-br").await;
    join(&app, &bia, &invite(&app, &ana, "quake-br").await).await;

    let item = latest(&app, "/tenants/quake-br/audit?action=tenant", &ana).await;
    assert_eq!(item["action"], "tenant.created");
    assert_eq!(item["actor"]["user_id"], ana.id);
    assert_eq!(item["target"]["type"], "tenant");
    assert_eq!(item["target"]["label"], "Tenant quake-br");

    // Nome, descrição longa (sem os valores) e endereço.
    let long = "x".repeat(300);
    let body = json!({ "name": "Quake Brasil", "description": long, "slug": "quake-brasil" });
    let (status, saved) = patch(&app, "/tenants/quake-br", &ana, body).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let item = latest(&app, "/tenants/quake-brasil/audit", &ana).await;
    assert_eq!(item["action"], "tenant.settings_changed");
    assert_eq!(
        item["changes"],
        json!({
            "name": { "from": "Tenant quake-br", "to": "Quake Brasil" },
            "description": {},
            "slug": { "from": "quake-br", "to": "quake-brasil" },
        })
    );
    assert_eq!(item["target"]["label"], "Quake Brasil");

    // O mesmo de novo não grava.
    let before = recorded(&db).await.len();
    let body = json!({ "name": "Quake Brasil", "slug": "quake-brasil" });
    let (status, _) = patch(&app, "/tenants/quake-brasil", &ana, body).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(recorded(&db).await.len(), before);

    let body = json!({ "user_id": bia.id, "confirm_slug": "quake-brasil" });
    let uri = "/tenants/quake-brasil/transfer-ownership";
    let (status, _) = post(&app, uri, &ana, body).await;
    assert_eq!(status, StatusCode::OK);
    let item = latest(&app, "/tenants/quake-brasil/audit", &bia).await;
    assert_eq!(item["action"], "tenant.ownership_transferred");
    assert_eq!(item["actor"]["user_id"], ana.id);
    assert_eq!(item["target"]["id"], bia.id);
    assert_eq!(item["target"]["type"], "user");
    let (_, page) = get(&app, "/admin/audit?tenant=quake-brasil", &root).await;
    assert!(actions(&page).contains(&"tenant.created"));
}

#[tokio::test]
async fn the_logo_and_the_cover_are_opaque_changes() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, _state, _s3, ana) = images::app_with_bucket(&db).await;
    for (base, field) in [
        ("/tenants/quake-br/logo", "logo"),
        ("/tenants/quake-br/cover", "cover"),
    ] {
        let (status, upload) = images::request(&app, &ana, base, 1000).await;
        assert_eq!(status, StatusCode::CREATED, "{upload}");
        images::put_to_bucket(&upload, vec![7; 1000]).await;
        let (status, image) = images::attach(&app, &ana, base, &upload["id"]).await;
        assert_eq!(status, StatusCode::OK, "{image}");
        let item = latest(&app, "/tenants/quake-br/audit", &ana).await;
        assert_eq!(item["action"], "tenant.settings_changed");
        assert_eq!(item["changes"], json!({ field: {} }));
        assert_eq!(item["target"]["type"], "tenant");

        let (status, _) = delete(&app, base, &ana).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let item = latest(&app, "/tenants/quake-br/audit", &ana).await;
        assert_eq!(item["changes"], json!({ field: {} }));
        // Remover de novo não muda nada, nem grava.
        let total = recorded(&db).await.len();
        delete(&app, base, &ana).await;
        assert_eq!(recorded(&db).await.len(), total);
    }
}

#[tokio::test]
async fn the_deletion_is_scheduled_cancelled_and_done_by_the_system() {
    let (db, _lease) = crate::db::test_db().await;
    let state = state(db.clone());
    let app = app_from(state.clone());
    let ana = user(&db, "Ana").await;
    let bia = user(&db, "Bia").await;
    let root = superadmin(&db, "Root").await;
    create(&app, &ana, "quake-br").await;
    join(&app, &bia, &invite(&app, &ana, "quake-br").await).await;
    start(&app, &ana, copa(single(1, 1)), &[&ana, &bia]).await;
    set_status(&db, "copa", "finished").await;
    let uri = "/tenants/quake-br/deletion";
    let confirm = json!({ "confirm_slug": "quake-br" });

    let (status, body) = post(&app, uri, &ana, confirm.clone()).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let item = latest(&app, "/tenants/quake-br/audit", &ana).await;
    assert_eq!(item["action"], "tenant.deletion_scheduled");
    assert_eq!(item["actor"]["user_id"], ana.id);
    assert!(item["details"]["deletes_at"].is_string(), "{item}");

    let (status, _) = delete(&app, uri, &ana).await;
    assert_eq!(status, StatusCode::OK);
    let item = latest(&app, "/tenants/quake-br/audit", &ana).await;
    assert_eq!(item["action"], "tenant.deletion_cancelled");
    // Cancelar sem agendamento é 409 e não grava.
    let total = recorded(&db).await.len();
    let (status, _) = delete(&app, uri, &ana).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(recorded(&db).await.len(), total);

    post(&app, uri, &ana, confirm).await;
    let later = Utc::now() + Duration::days(8);
    let tick = realtime::tick(&state, later).await.unwrap().unwrap();
    assert_eq!(tick.deleted_tenants, 1);
    // A comunidade e a cascata se foram; o registro fica, visto pelo superadmin.
    let (_, page) = get(&app, "/admin/audit?action=tenant.deleted", &root).await;
    assert_eq!(actions(&page), ["tenant.deleted"]);
    let item = &page["items"][0];
    assert_eq!(
        (&item["origin"], &item["actor"]),
        (&json!("system"), &Value::Null)
    );
    assert_eq!(item["tenant"]["slug"], Value::Null);
    assert_eq!(item["tenant"]["label"], "Tenant quake-br");
    assert_eq!(item["target"]["label"], "Tenant quake-br");
    let (_, page) = get(&app, "/admin/audit?action=tenant", &root).await;
    assert_eq!(
        actions(&page),
        [
            "tenant.deleted",
            "tenant.deletion_scheduled",
            "tenant.deletion_cancelled",
            "tenant.deletion_scheduled",
            "tenant.created"
        ]
    );
}

#[tokio::test]
async fn deleting_at_once_is_recorded_by_the_owner() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _bia) = quake_br(&db).await;
    let root = superadmin(&db, "Root").await;
    let (status, body) = post(
        &app,
        "/tenants/quake-br/deletion",
        &ana,
        json!({ "confirm_slug": "quake-br" }),
    )
    .await;
    assert_eq!(
        (status, body),
        (StatusCode::OK, json!({ "outcome": "deleted" }))
    );
    let (_, page) = get(&app, "/admin/audit?action=tenant.deleted", &root).await;
    let item = &page["items"][0];
    assert_eq!(item["origin"], "user");
    assert_eq!(item["actor"]["user_id"], ana.id);
    assert_eq!(item["tenant"]["slug"], Value::Null);
    assert_eq!(item["target"]["label"], "Tenant quake-br");
}

#[tokio::test]
async fn members_join_leave_are_removed_and_change_nickname() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    let caio = member(&app, &db, &ana, "Caio").await;
    let audit = "/tenants/quake-br/audit";

    let (_, page) = get(&app, &format!("{audit}?action=member.joined"), &ana).await;
    assert_eq!(actions(&page).len(), 2);
    let item = &page["items"][0];
    assert_eq!(item["actor"]["user_id"], caio.id);
    assert_eq!(item["target"]["id"], caio.id);
    // Aceitar o link sendo membro não é entrar de novo.
    join(&app, &caio, &invite(&app, &ana, "quake-br").await).await;
    let (_, page) = get(&app, &format!("{audit}?action=member.joined"), &ana).await;
    assert_eq!(actions(&page).len(), 2);

    // Apelido: muda e grava; o mesmo não grava.
    let me = "/tenants/quake-br/me";
    let (status, _) = patch(&app, me, &bia, json!({ "nickname": "Bibia" })).await;
    assert_eq!(status, StatusCode::OK);
    let item = latest(&app, audit, &ana).await;
    assert_eq!(item["action"], "member.nickname_changed");
    assert_eq!(item["actor"]["user_id"], bia.id);
    assert_eq!(item["target"]["id"], bia.id);
    assert_eq!(
        item["changes"],
        json!({ "nickname": { "from": "Bia", "to": "Bibia" } })
    );
    let total = recorded(&db).await.len();
    patch(&app, me, &bia, json!({ "nickname": "Bibia" })).await;
    assert_eq!(recorded(&db).await.len(), total);
    // Trocado pelo owner: ele agiu, ela é o alvo.
    let uri = format!("/tenants/quake-br/members/{}/nickname", bia.id);
    put(&app, &uri, &ana, json!({ "nickname": "Bia" })).await;
    let item = latest(&app, audit, &ana).await;
    assert_eq!(item["action"], "member.nickname_changed");
    assert_eq!(item["actor"]["user_id"], ana.id);
    assert_eq!(item["target"]["id"], bia.id);

    // Removido pela organização: o alvo é quem saiu.
    let uri = format!("/tenants/quake-br/members/{}", caio.id);
    let (status, _) = delete(&app, &uri, &ana).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let item = latest(&app, audit, &ana).await;
    assert_eq!(item["action"], "member.removed");
    assert_eq!(item["actor"]["user_id"], ana.id);
    assert_eq!(item["target"]["id"], caio.id);

    // Saiu sozinha.
    let (status, _) = delete(&app, me, &bia).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let item = latest(&app, audit, &ana).await;
    assert_eq!(item["action"], "member.left");
    assert_eq!(item["origin"], "user");
    assert_eq!(item["actor"]["user_id"], bia.id);
    assert_eq!(item["target"]["id"], bia.id);

    // Voltar pelo convite é entrar de novo.
    join(&app, &bia, &invite(&app, &ana, "quake-br").await).await;
    let item = latest(&app, audit, &ana).await;
    assert_eq!(item["action"], "member.joined");
}

#[tokio::test]
async fn leaving_by_account_deletion_is_the_systems() {
    let (db, _lease) = crate::db::test_db().await;
    let state = state(db.clone());
    let app = app_from(state.clone());
    let ana = user(&db, "Ana").await;
    create(&app, &ana, "quake-br").await;
    let rapha = crate::auth::signup(&app, &db, "Rapha", "senha forte 1").await;
    join(&app, &rapha, &invite(&app, &ana, "quake-br").await).await;
    sqlx::query!(
        "update users set deletion_due_at = now() + interval '7 days' where id = $1",
        rapha.id
    )
    .execute(&db)
    .await
    .unwrap();
    let tick = realtime::tick(&state, Utc::now() + Duration::days(8))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(tick.deleted_accounts, 1);

    let item = latest(&app, "/tenants/quake-br/audit", &ana).await;
    assert_eq!(item["action"], "member.left");
    assert_eq!(
        (&item["origin"], &item["actor"]),
        (&json!("system"), &Value::Null)
    );
    assert_eq!(item["target"]["id"], rapha.id);
    assert_eq!(item["tenant"]["label"], "Tenant quake-br");
}

#[tokio::test]
async fn rotating_a_link_never_records_the_token() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _bia) = quake_br(&db).await;
    let olga = organizer(&app, &db, &ana, "Olga").await;
    create_tournament(&app, &ana, duel("copa")).await;
    publish(&app, &ana, "copa").await;
    let audit = "/tenants/quake-br/audit";

    let (status, community) = post_empty(&app, "/tenants/quake-br/invite/rotate", &olga).await;
    assert_eq!(status, StatusCode::OK, "{community}");
    let item = latest(&app, audit, &ana).await;
    assert_eq!(item["action"], "invite.rotated");
    assert_eq!(item["actor"]["user_id"], olga.id);
    assert_eq!(item["tournament"], Value::Null);
    assert_eq!(item["target"]["type"], "tenant");

    let uri = "/tenants/quake-br/tournaments/copa/invite/rotate";
    let (status, link) = post_empty(&app, uri, &olga).await;
    assert_eq!(status, StatusCode::OK, "{link}");
    let item = latest(&app, audit, &ana).await;
    assert_eq!(item["action"], "invite.rotated");
    assert_eq!(item["tournament"]["slug"], "copa");
    assert_eq!(item["target"]["type"], "tournament");

    for token in [&community["token"], &link["token"]] {
        let token = token.as_str().unwrap();
        assert!(rows(&db).await.iter().all(|row| !row.contains(token)));
    }
}

#[tokio::test]
async fn the_discord_webhook_is_recorded_without_its_address() {
    let (db, _lease) = crate::db::test_db().await;
    let s = crate::discord::configured(&db, &["match.ready"]).await;
    let audit = "/tenants/quake-br/audit?action=discord";
    let uri = crate::discord::URI;

    let item = latest(&s.app, audit, &s.ana).await;
    assert_eq!(item["action"], "discord.webhook_changed");
    assert_eq!(item["details"], json!({ "state": "set" }));
    assert_eq!(item["actor"]["user_id"], s.ana.id);

    // Sem endereço, os avisos, o idioma e as menções: o que mudou, sem a URL.
    let mut body = crate::discord::config(&[]);
    body.as_object_mut().unwrap().remove("url");
    body["locale"] = json!("es");
    let (status, _) = put(&s.app, uri, &s.ana, body.clone()).await;
    assert_eq!(status, StatusCode::OK);
    let item = latest(&s.app, audit, &s.ana).await;
    assert_eq!(item["details"], json!({ "state": "updated" }));
    assert_eq!(
        item["changes"],
        json!({
            "events": { "from": ["match.ready"], "to": [] },
            "locale": { "from": "pt", "to": "es" },
        })
    );
    // O mesmo de novo, sem endereço ou com o mesmo endereço, não grava.
    let total = recorded(&db).await.len();
    put(&s.app, uri, &s.ana, body.clone()).await;
    body["url"] = json!(crate::discord::webhook_url());
    let (status, _) = put(&s.app, uri, &s.ana, body.clone()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(recorded(&db).await.len(), total);
    // O mesmo endereço com outra escolha é "updated", não troca de webhook.
    body["mention_players"] = json!(false);
    put(&s.app, uri, &s.ana, body).await;
    let item = latest(&s.app, audit, &s.ana).await;
    assert_eq!(item["details"], json!({ "state": "updated" }));
    assert_eq!(
        item["changes"],
        json!({ "mention_players": { "from": true, "to": false } })
    );

    // Outro endereço: trocado, com o que mudou junto.
    let other = "https://discord.com/api/webhooks/42/outro-token-secreto-42";
    let mut body = crate::discord::config(&[]);
    body["url"] = json!(other);
    let (status, _) = put(&s.app, uri, &s.ana, body).await;
    assert_eq!(status, StatusCode::OK);
    let item = latest(&s.app, audit, &s.ana).await;
    assert_eq!(item["details"], json!({ "state": "replaced" }));
    assert_eq!(
        item["changes"],
        json!({
            "locale": { "from": "es", "to": "pt" },
            "mention_players": { "from": false, "to": true },
        })
    );

    // O teste não grava.
    let total = recorded(&db).await.len();
    let test = json!({ "url": crate::discord::config(&[])["url"] });
    post(&s.app, &format!("{uri}/test"), &s.ana, test).await;
    assert_eq!(recorded(&db).await.len(), total);

    let (status, _) = delete(&s.app, uri, &s.ana).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let item = latest(&s.app, audit, &s.ana).await;
    assert_eq!(item["details"], json!({ "state": "removed" }));
    // Remover de novo não grava, nem mudar as escolhas sem webhook (422).
    delete(&s.app, uri, &s.ana).await;
    let mut body = crate::discord::config(&[]);
    body.as_object_mut().unwrap().remove("url");
    let (status, body) = put(&s.app, uri, &s.ana, body).await;
    assert_eq!(
        (status, body),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            err("discord.url_required")
        )
    );
    let (_, page) = get(&s.app, audit, &s.ana).await;
    assert_eq!(actions(&page).len(), 5);

    // Nem os endereços nem os tokens estão em nenhuma linha.
    let url = crate::discord::webhook_url();
    let token = url.rsplit('/').next().unwrap();
    assert!(rows(&db).await.iter().all(|row| {
        !row.contains(token)
            && !row.contains("outro-token-secreto-42")
            && !row.contains("discord.com")
    }));
}

#[tokio::test]
async fn the_rating_settings_and_adjustments() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    let audit = "/tenants/quake-br/audit";
    let settings = "/tenants/quake-br/ratings/settings";

    let new = json!({ "initial": 1200, "k_min": 32, "k_max": 80, "k_decay": 10 });
    let (status, _) = put(&app, settings, &ana, new.clone()).await;
    assert_eq!(status, StatusCode::OK);
    let item = latest(&app, audit, &ana).await;
    assert_eq!(item["action"], "rating.settings_changed");
    assert_eq!(
        item["changes"],
        json!({ "initial": { "from": 1500, "to": 1200 } })
    );
    // O mesmo de novo não grava.
    let total = recorded(&db).await.len();
    put(&app, settings, &ana, new).await;
    assert_eq!(recorded(&db).await.len(), total);
    // Sobre o que já estava gravado, o antes é o gravado (não o padrão).
    let new = json!({ "initial": 1200, "k_min": 24, "k_max": 80, "k_decay": 10 });
    let (status, saved) = put(&app, settings, &ana, new.clone()).await;
    assert_eq!((status, saved), (StatusCode::OK, new));
    let item = latest(&app, audit, &ana).await;
    assert_eq!(
        item["changes"],
        json!({ "k_min": { "from": 32, "to": 24 } })
    );

    let uri = format!("/tenants/quake-br/ratings/{}/adjustments", bia.id);
    let body = json!({ "delta": -25, "reason": "Punição" });
    let (status, body) = post(&app, &uri, &ana, body).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let item = latest(&app, audit, &ana).await;
    assert_eq!(item["action"], "rating.adjusted");
    assert_eq!(item["actor"]["user_id"], ana.id);
    assert_eq!(item["target"]["id"], bia.id);
    assert_eq!(
        item["details"],
        json!({ "delta": -25, "reason": "Punição" })
    );
}

#[tokio::test]
async fn the_administration_records_feedback_and_scanners() {
    let (db, _lease) = crate::db::test_db().await;
    let state = state(db.clone());
    let app = app_from(state.clone());
    let root = superadmin(&db, "Root").await;
    let ana = user(&db, "Ana").await;
    let id = feedback::send(&app, &ana, json!({})).await;
    let (status, _) = delete(&app, &format!("/admin/feedback/{id}"), &root).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    // Excluir de novo é 404 e não grava.
    let (status, _) = delete(&app, &format!("/admin/feedback/{id}"), &root).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    state.bans.ban(
        &api::shared::ClientIp(Some("203.0.113.7".parse().unwrap())),
        "teste",
    );
    let body = json!({ "ip": "203.0.113.7" });
    let (status, _) = post(&app, "/admin/scanners/unban", &root, body.clone()).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = post(&app, "/admin/scanners/unban", &root, body).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (_, page) = get(&app, "/admin/audit", &root).await;
    assert_eq!(actions(&page), ["scanner.unbanned", "feedback.deleted"]);
    let scanner = &page["items"][0];
    assert_eq!(scanner["actor"]["user_id"], root.id);
    assert_eq!(scanner["tenant"], Value::Null);
    assert_eq!(
        (&scanner["target"]["type"], &scanner["target"]["label"]),
        (&json!("scanner"), &json!("203.0.113.7"))
    );
    let deleted = &page["items"][1];
    assert_eq!(deleted["target"]["type"], "feedback");
    assert_eq!(deleted["target"]["id"], id);
    assert_eq!(deleted["tenant"], Value::Null);
}
