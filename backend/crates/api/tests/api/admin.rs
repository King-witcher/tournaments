//! A área de administração além do feedback (que fica em `feedback::triage`):
//! comunidades e contas com busca, e os scanners banidos com "tirar o ban".
//! Quem não é superadmin recebe 404 em tudo (`feedback::triage`).

use api::shared::ClientIp;
use axum::http::StatusCode;
use serde_json::{Value, json};

use crate::common::*;
use crate::feedback::superadmin;

fn field<'a>(page: &'a Value, name: &str) -> Vec<&'a Value> {
    page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| &item[name])
        .collect()
}

#[tokio::test]
async fn communities_with_owner_and_counts() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _bia) = quake_br(&db).await;
    create_tournament(&app, &ana, duel("copa")).await;
    create(&app, &ana, "arena-sul").await;
    let root = superadmin(&db, "Root").await;

    let (status, page) = get(&app, "/admin/tenants", &root).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert_eq!(
        field(&page, "slug"),
        [&json!("arena-sul"), &json!("quake-br")]
    );
    let quake = &page["items"][1];
    assert_eq!(
        quake["owner"],
        json!({ "user_id": ana.id, "display_name": "Ana" })
    );
    assert_eq!(
        (&quake["members"], &quake["tournaments"]),
        (&json!(2), &json!(1))
    );
    assert_eq!(quake["deletion_due_at"], Value::Null);

    let (_, found) = get(&app, "/admin/tenants?q=QUAKE", &root).await;
    assert_eq!(
        (field(&found, "slug"), &found["total"]),
        (vec![&json!("quake-br")], &json!(1))
    );
    let (_, found) = get(&app, "/admin/tenants?q=sul", &root).await;
    assert_eq!(field(&found, "slug"), [&json!("arena-sul")]);
    let (_, none) = get(&app, "/admin/tenants?q=%25", &root).await;
    assert_eq!(none["total"], 0);
}

#[tokio::test]
async fn accounts_with_logins_and_communities() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    let root = superadmin(&db, "Root").await;
    sqlx::query!(
        "insert into user_identities (provider, provider_user_id, user_id) values ('discord', '42', $1)",
        bia.id
    )
    .execute(&db)
    .await
    .unwrap();

    let (status, page) = get(&app, "/admin/accounts", &root).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert_eq!(page["total"], 3);
    let (_, found) = get(&app, &format!("/admin/accounts?q={}", bia.id), &root).await;
    let b = &found["items"][0];
    assert_eq!(
        (&b["display_name"], &b["discord"], &b["google"]),
        (&json!("Bia"), &json!(true), &json!(false))
    );
    assert_eq!(
        b["tenants"],
        json!([{ "slug": "quake-br", "name": "Tenant quake-br" }])
    );
    assert_eq!(
        (&b["deleted"], &b["is_superadmin"]),
        (&json!(false), &json!(false))
    );
    let (_, found) = get(&app, "/admin/accounts?q=ana", &root).await;
    assert_eq!(field(&found, "user_id"), [&json!(ana.id)]);
    let (_, found) = get(&app, "/admin/accounts?q=root", &root).await;
    assert_eq!(found["items"][0]["is_superadmin"], true);
}

#[tokio::test]
async fn a_ban_can_be_lifted() {
    let (db, _lease) = crate::db::test_db().await;
    let st = state(db.clone());
    let app = app_from(st.clone());
    let root = superadmin(&db, "Root").await;
    st.bans
        .ban(&ClientIp(Some("203.0.113.7".parse().unwrap())), "teste");

    let (status, bans) = get(&app, "/admin/scanners", &root).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        (&bans["total"], &bans["page_size"]),
        (&json!(1), &json!(25))
    );
    assert_eq!(bans["items"][0]["ip"], "203.0.113.7");
    assert!(bans["items"][0]["until"].is_string());
    let (status, e) = get(&app, "/admin/scanners?page=0", &root).await;
    assert_eq!(
        (status, e),
        (StatusCode::BAD_REQUEST, err("request.invalid_query"))
    );
    let (_, empty) = get(&app, "/admin/scanners?page=2", &root).await;
    assert_eq!((&empty["items"], &empty["total"]), (&json!([]), &json!(1)));

    let body = json!({ "ip": "203.0.113.7" });
    let (status, _) = post(&app, "/admin/scanners/unban", &root, body.clone()).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(st.bans.list().is_empty());
    let (status, e) = post(&app, "/admin/scanners/unban", &root, body).await;
    assert_eq!(
        (status, e),
        (StatusCode::NOT_FOUND, err("scanners.not_banned"))
    );
}
