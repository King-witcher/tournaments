//! Regras do registro de auditoria no banco: o catálogo das ações (o mesmo
//! do `Action` da API), o escopo de cada domínio, quem agiu, o alvo, o JSON,
//! o IP só nos eventos de conta, e o registro que sobrevive à exclusão da
//! comunidade e da conta.

use api::audit::Action;

use super::*;

/// Um evento válido de `action`: os de conta sobre `user`, os outros na
/// comunidade `tenant`.
async fn insert(db: &PgPool, action: &str, user: i64, tenant: i64) -> Result<u64, sqlx::Error> {
    let unscoped = matches!(
        action.split('.').next(),
        Some("account" | "admin" | "feedback" | "scanner")
    );
    let (tenant, label) = if unscoped {
        (None, None)
    } else {
        (Some(tenant), Some("Quake BR"))
    };
    let (target_type, target_id) = if action.starts_with("account.") {
        (Some("user"), Some(user))
    } else {
        (None, None)
    };
    sqlx::query(
        "insert into audit_events
             (action, origin, actor_id, tenant_id, tenant_label, target_type, target_id)
         values ($1, 'user', $2, $3, $4, $5, $6)",
    )
    .bind(action)
    .bind(user)
    .bind(tenant)
    .bind(label)
    .bind(target_type)
    .bind(target_id)
    .execute(db)
    .await
    .map(|r| r.rows_affected())
}

async fn quake(db: &PgPool) -> (User, i64) {
    let app = app(db.clone());
    let ana = user(db, "Ana").await;
    create(&app, &ana, "quake-br").await;
    let id = sqlx::query_scalar!("select id from tenants where slug = 'quake-br'")
        .fetch_one(db)
        .await
        .unwrap();
    (ana, id)
}

#[tokio::test]
async fn the_catalog_is_the_apis() {
    let (db, _lease) = crate::db::test_db().await;
    let (ana, tenant) = quake(&db).await;
    for action in Action::ALL {
        insert(&db, action.code(), ana.id, tenant)
            .await
            .unwrap_or_else(|e| panic!("{action}: {e}"));
    }
    assert_eq!(
        rejected(insert(&db, "member.promoted", ana.id, tenant).await),
        rule(CHECK, "audit_events_action")
    );
    let total = count(&db, "select count(distinct action) from audit_events").await;
    assert_eq!(total as usize, Action::ALL.len());
}

#[tokio::test]
async fn shape_of_an_event() {
    let (db, _lease) = crate::db::test_db().await;
    let (ana, tenant) = quake(&db).await;
    let a = ana.id;
    let t = tenant;
    for (sql, name) in [
        (
            format!("insert into audit_events (action, origin, actor_id, tenant_id, tenant_label) values ('invite.rotated', 'bot', {a}, {t}, 'Q')"),
            "audit_events_origin",
        ),
        (
            format!("insert into audit_events (action, origin, actor_id, tenant_id, tenant_label) values ('invite.rotated', 'system', {a}, {t}, 'Q')"),
            "audit_events_system_actor",
        ),
        (
            format!("insert into audit_events (action, origin, actor_id) values ('invite.rotated', 'user', {a})"),
            "audit_events_scope",
        ),
        (
            format!("insert into audit_events (action, origin, tenant_id, tenant_label) values ('feedback.deleted', 'user', {t}, 'Q')"),
            "audit_events_scope",
        ),
        (
            format!("insert into audit_events (action, origin, actor_id, tenant_id) values ('invite.rotated', 'user', {a}, {t})"),
            "audit_events_tenant_labeled",
        ),
        (
            format!("insert into audit_events (action, origin, actor_id, tenant_id, tenant_label, tournament_id) values ('invite.rotated', 'user', {a}, {t}, 'Q', 1)"),
            "audit_events_tournament_labeled",
        ),
        (
            "insert into audit_events (action, origin, tournament_id, tournament_label) values ('scanner.unbanned', 'user', 1, 'C')".to_owned(),
            "audit_events_tournament_in_tenant",
        ),
        (
            format!("insert into audit_events (action, origin, tenant_id, tenant_label) values ('invite.rotated', 'user', {t}, '')"),
            "audit_events_tenant_label",
        ),
        (
            format!("insert into audit_events (action, origin, tenant_id, tenant_label, target_label) values ('invite.rotated', 'user', {t}, 'Q', 'x')"),
            "audit_events_target",
        ),
        (
            format!("insert into audit_events (action, origin, tenant_id, tenant_label, target_type) values ('invite.rotated', 'user', {t}, 'Q', 'match_key')"),
            "audit_events_target_type",
        ),
        (
            format!("insert into audit_events (action, origin, tenant_id, tenant_label, target_type, target_id, target_label) values ('member.joined', 'user', {t}, 'Q', 'user', {a}, 'Ana')"),
            "audit_events_target_user",
        ),
        (
            format!("insert into audit_events (action, origin, tenant_id, tenant_label, target_type) values ('member.joined', 'user', {t}, 'Q', 'user')"),
            "audit_events_target_user",
        ),
        (
            format!("insert into audit_events (action, origin, target_type, target_id, target_label) values ('account.created', 'user', 'tenant', {t}, 'Q')"),
            "audit_events_account_target",
        ),
        (
            format!("insert into audit_events (action, origin, tenant_id, tenant_label, ip) values ('member.joined', 'user', {t}, 'Q', '10.0.0.1')"),
            "audit_events_request",
        ),
        (
            format!("insert into audit_events (action, origin, tenant_id, tenant_label, user_agent) values ('member.joined', 'user', {t}, 'Q', 'x')"),
            "audit_events_request",
        ),
        (
            format!("insert into audit_events (action, origin, target_type, target_id, user_agent) values ('account.created', 'user', 'user', {a}, '')"),
            "audit_events_user_agent",
        ),
        (
            format!("insert into audit_events (action, origin, tenant_id, tenant_label, details) values ('member.joined', 'user', {t}, 'Q', '[]')"),
            "audit_events_details",
        ),
        (
            format!("insert into audit_events (action, origin, actor_id, tenant_id, tenant_label) values ('admin.impersonation_started', 'user', {a}, {t}, 'Q')"),
            "audit_events_scope",
        ),
        (
            format!("insert into audit_events (action, origin, tenant_id, tenant_label, impersonator_id) values ('member.joined', 'user', {t}, 'Q', {a})"),
            "audit_events_impersonator",
        ),
        (
            format!("insert into audit_events (action, origin, actor_id, tenant_id, tenant_label, impersonator_id) values ('member.joined', 'user', {a}, {t}, 'Q', {a})"),
            "audit_events_impersonator",
        ),
    ] {
        assert_eq!(rejected(exec(&db, &sql).await), rule(CHECK, name), "{sql}");
    }
    // O que mudou: só `{from, to}` ou `{}` por campo.
    for changes in [
        "[]",
        r#"{"a": 1}"#,
        r#"{"a": {"from": 1}}"#,
        r#"{"a": {"from": 1, "to": 2, "by": 3}}"#,
    ] {
        let sql = format!(
            "insert into audit_events (action, origin, tenant_id, tenant_label, changes)
             values ('member.joined', 'user', {t}, 'Q', '{changes}')"
        );
        assert_eq!(
            rejected(exec(&db, &sql).await),
            rule(CHECK, "audit_events_changes"),
            "{changes}"
        );
    }
    let ok = format!(
        r#"insert into audit_events (action, origin, tenant_id, tenant_label, target_type, target_label, changes)
           values ('match.result_set', 'system', {t}, 'Q', 'match', 'wb-1-1',
                   '{{"role": {{"from": null, "to": "x"}}, "rules": {{}}}}')"#
    );
    assert_eq!(exec(&db, &ok).await.unwrap(), 1);
}

#[tokio::test]
async fn the_record_outlives_the_community_and_the_account() {
    let (db, _lease) = crate::db::test_db().await;
    let (ana, tenant) = quake(&db).await;
    let bia = user(&db, "Bia").await;
    insert(&db, "member.joined", ana.id, tenant).await.unwrap();
    insert(&db, "account.signed_in", bia.id, tenant)
        .await
        .unwrap();
    exec(&db, "delete from tenants").await.unwrap();
    // A linha de users nunca sai (a conta é anonimizada), mas se sair o
    // evento fica, sem quem agiu.
    exec(&db, &format!("delete from users where id = {}", bia.id))
        .await
        .unwrap();
    assert_eq!(count(&db, "select count(*) from audit_events").await, 3);
    assert_eq!(
        count(
            &db,
            "select count(*) from audit_events where actor_id is null"
        )
        .await,
        1
    );
}
