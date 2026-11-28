//! A personificação: o superadmin vê o site como outra conta, só vendo ou
//! também agindo, e volta (`auth/impersonation.rs`).

use api::shared::token::{hash_token, hex};
use axum::{
    Router,
    http::{Method, StatusCode},
};
use chrono::{TimeDelta, Utc};
use redis::Cmd;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::common::{
    User, app, call, create, delete, err, get, patch, post, put, redis, sessions, user,
};
use crate::feedback::superadmin;

async fn impersonate(app: &Router, admin: &User, user_id: i64, write: bool) -> (StatusCode, Value) {
    let uri = format!("/admin/accounts/{user_id}/impersonation");
    post(app, &uri, admin, json!({ "write": write })).await
}

async fn go_back(app: &Router, admin: &User) {
    let (status, body) = delete(app, "/auth/impersonation", admin).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
}

/// As ações do registro da administração, da mais nova.
async fn admin_actions(app: &Router, admin: &User) -> Vec<Value> {
    let (status, page) = get(app, "/admin/audit", admin).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    page["items"].as_array().unwrap().clone()
}

#[tokio::test]
async fn only_a_live_account_that_is_not_superadmin() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let root = superadmin(&db, "Root").await;
    let other_root = superadmin(&db, "Raiz").await;
    let ana = user(&db, "Ana").await;
    let gone = user(&db, "Excluída").await;
    sqlx::query!(
        "update users set display_name = '', deleted_at = now() where id = $1",
        gone.id
    )
    .execute(&db)
    .await
    .unwrap();

    // Como toda a área: quem não é superadmin recebe o 404 sem corpo.
    assert_eq!(
        impersonate(&app, &ana, root.id, false).await,
        (StatusCode::NOT_FOUND, Value::Null)
    );
    for (user_id, status, code) in [
        (root.id, StatusCode::CONFLICT, "admin.impersonation_self"),
        (
            other_root.id,
            StatusCode::CONFLICT,
            "admin.impersonation_superadmin",
        ),
        (gone.id, StatusCode::CONFLICT, "admin.account_deleted"),
        (0, StatusCode::NOT_FOUND, "admin.account_not_found"),
    ] {
        assert_eq!(
            impersonate(&app, &root, user_id, true).await,
            (status, err(code)),
            "{code}"
        );
    }
    let (_, me) = get(&app, "/me", &root).await;
    assert_eq!(
        (&me["id"], &me["impersonation"]),
        (&json!(root.id), &Value::Null)
    );
}

#[tokio::test]
async fn seeing_as_the_account_refuses_every_write_and_goes_back() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let root = superadmin(&db, "Root").await;
    let ana = user(&db, "Ana").await;
    create(&app, &ana, "quake-br").await;

    let before = Utc::now();
    assert_eq!(
        impersonate(&app, &root, ana.id, false).await,
        (StatusCode::NO_CONTENT, Value::Null)
    );
    let (_, me) = get(&app, "/me", &root).await;
    assert_eq!(
        (
            &me["id"],
            &me["is_superadmin"],
            &me["impersonation"]["write"]
        ),
        (&json!(ana.id), &json!(false), &json!(false))
    );
    let expires: chrono::DateTime<Utc> =
        serde_json::from_value(me["impersonation"]["expires_at"].clone()).unwrap();
    assert!(
        expires >= before + TimeDelta::minutes(59)
            && expires <= Utc::now() + TimeDelta::minutes(60)
    );
    // Vê o que a conta vê, inclusive a comunidade dela.
    let (status, _) = get(&app, "/tenants/quake-br", &root).await;
    assert_eq!(status, StatusCode::OK);
    // A administração fecha até voltar.
    let (status, body) = get(&app, "/admin/accounts", &root).await;
    assert_eq!((status, body), (StatusCode::NOT_FOUND, Value::Null));

    for (method, uri, body) in [
        (
            Method::POST,
            "/tenants",
            Some(json!({ "slug": "arena", "name": "Arena" })),
        ),
        (
            Method::PATCH,
            "/me",
            Some(json!({ "display_name": "Outra" })),
        ),
        (Method::POST, "/me/notifications/read", Some(json!({}))),
    ] {
        assert_eq!(
            call(&app, method.clone(), uri, Some(&root), body).await,
            (StatusCode::FORBIDDEN, err("auth.impersonation_read_only")),
            "{method} {uri}"
        );
    }
    // O que só a própria pessoa faz é outra recusa.
    let (status, body) = get(&app, "/me/export", &root).await;
    assert_eq!(
        (status, body),
        (StatusCode::FORBIDDEN, err("auth.impersonation_forbidden"))
    );

    go_back(&app, &root).await;
    let (_, me) = get(&app, "/me", &root).await;
    assert_eq!(
        (&me["id"], &me["impersonation"]),
        (&json!(root.id), &Value::Null)
    );
    // Voltar de novo não muda nada.
    go_back(&app, &root).await;

    let actions = admin_actions(&app, &root).await;
    let started = actions
        .iter()
        .find(|e| e["action"] == "admin.impersonation_started")
        .unwrap();
    assert_eq!(
        (
            &started["actor"]["user_id"],
            &started["target"]["id"],
            &started["details"]
        ),
        (&json!(root.id), &json!(ana.id), &json!({ "write": false }))
    );
    let ended = &actions[0];
    assert_eq!(
        (
            &ended["action"],
            &ended["actor"]["user_id"],
            &ended["target"]["id"],
            &ended["impersonated"]
        ),
        (
            &json!("admin.impersonation_ended"),
            &json!(root.id),
            &json!(ana.id),
            &json!(false)
        )
    );
}

#[tokio::test]
async fn acting_as_the_account_records_the_admin_beside_it() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let root = superadmin(&db, "Root").await;
    let ana = user(&db, "Ana").await;

    assert_eq!(
        impersonate(&app, &root, ana.id, true).await.0,
        StatusCode::NO_CONTENT
    );
    create(&app, &root, "quake-br").await;
    let (status, body) = patch(&app, "/me", &root, json!({ "display_name": "Ana 2" })).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // Nem agindo: senha, email, sessões e exclusão são só da pessoa.
    let (status, body) = put(
        &app,
        "/auth/email",
        &root,
        json!({ "email": "x@example.com" }),
    )
    .await;
    assert_eq!(
        (status, body),
        (StatusCode::FORBIDDEN, err("auth.impersonation_forbidden"))
    );
    let (status, body) = delete(&app, "/auth/sessions", &root).await;
    assert_eq!(
        (status, body),
        (StatusCode::FORBIDDEN, err("auth.impersonation_forbidden"))
    );
    let (status, body) = post(&app, "/me/deletion", &root, json!({})).await;
    assert_eq!(
        (status, body),
        (StatusCode::FORBIDDEN, err("auth.impersonation_forbidden"))
    );

    // A comunidade é da conta, e quem agiu, nela, é a conta.
    let owner = sqlx::query_scalar!(
        "select user_id from tenant_members where role = 'owner' and tenant_id = (select id from tenants where slug = 'quake-br')"
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(owner, ana.id);
    let rows = sqlx::query!(
        r#"select action, actor_id, impersonator_id from audit_events
           where action in ('tenant.created', 'account.profile_changed') order by id"#
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(rows.len(), 2);
    for row in rows {
        assert_eq!(
            (row.actor_id, row.impersonator_id),
            (Some(ana.id), Some(root.id)),
            "{}",
            row.action
        );
    }

    // A organização vê que foi a administração, sem o nome; a administração, quem.
    let (_, page) = get(&app, "/tenants/quake-br/audit", &ana).await;
    let items = page["items"].as_array().unwrap();
    let created = items
        .iter()
        .find(|e| e["action"] == "tenant.created")
        .unwrap();
    assert_eq!(
        (
            &created["action"],
            &created["impersonated"],
            &created["impersonator"]
        ),
        (&json!("tenant.created"), &json!(true), &Value::Null)
    );
    go_back(&app, &root).await;
    let actions = admin_actions(&app, &root).await;
    let created = actions
        .iter()
        .find(|e| e["action"] == "tenant.created")
        .unwrap();
    assert_eq!(
        (&created["actor"]["user_id"], &created["impersonator"]),
        (
            &json!(ana.id),
            &json!({ "user_id": root.id, "name": "Root" })
        )
    );
    // O filtro de pessoa acha o que o superadmin fez como outra conta.
    let (_, mine) = get(
        &app,
        &format!("/admin/audit?person={}&action=tenant", root.id),
        &root,
    )
    .await;
    assert_eq!(mine["items"].as_array().unwrap().len(), 1);
}

/// Grava a personificação vencida direto na sessão de `who`, como o Redis a
/// guarda, e relê as sessões.
async fn expire_impersonation(db: &PgPool, who: &User, as_user: i64) {
    let token = who.cookie.strip_prefix("session=").unwrap();
    let hash = hex(&hash_token(token));
    let now = Utc::now().timestamp_millis();
    let json = json!({
        "user_id": who.id,
        "created_at": now,
        "impersonation": { "user_id": as_user, "write": true, "until": now - 1000 },
    });
    let redis = redis(db);
    let key = redis.key(format_args!("session:{hash}"));
    let () = redis.query(&Cmd::set(key, json.to_string())).await.unwrap();
    sessions(db).reload().await.unwrap();
}

#[tokio::test]
async fn the_hour_ends_back_in_the_admins_account() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let root = superadmin(&db, "Root").await;
    let ana = user(&db, "Ana").await;

    expire_impersonation(&db, &root, ana.id).await;
    let (_, me) = get(&app, "/me", &root).await;
    assert_eq!(
        (&me["id"], &me["impersonation"]),
        (&json!(root.id), &Value::Null)
    );
    let (status, _) = get(&app, "/admin/accounts", &root).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn an_account_deleted_meanwhile_leaves_the_admin_in_their_own() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let root = superadmin(&db, "Root").await;
    let ana = user(&db, "Ana").await;

    assert_eq!(
        impersonate(&app, &root, ana.id, false).await.0,
        StatusCode::NO_CONTENT
    );
    sqlx::query!(
        "update users set display_name = '', deleted_at = now() where id = $1",
        ana.id
    )
    .execute(&db)
    .await
    .unwrap();
    let (status, me) = get(&app, "/me", &root).await;
    assert_eq!((status, &me["id"]), (StatusCode::OK, &json!(root.id)));
}
