//! Testes de `members`: papéis e apelido aqui, sair e remover em
//! `departure`, o perfil com os torneios do membro em `profile`.

mod departure;
mod profile;
mod record;

use axum::http::StatusCode;
use serde_json::json;

use crate::common::*;

#[tokio::test]
async fn owner_promotes_and_demotes() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let ana = user(&db, "Ana").await;
    let bia = user(&db, "Bia").await;
    let caio = user(&db, "Caio").await;
    let eve = user(&db, "Eve").await;
    create(&app, &ana, "quake-br").await;
    create(&app, &eve, "da-eve").await;
    let token = invite(&app, &ana, "quake-br").await;
    join(&app, &bia, &token).await;
    join(&app, &caio, &token).await;
    let role_uri = |u: &User| format!("/tenants/quake-br/members/{}/role", u.id);

    let (status, member) = put(&app, &role_uri(&bia), &ana, json!({ "role": "organizer" })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(member["user_id"], bia.id);
    assert_eq!(member["role"], "organizer");
    assert_eq!(
        get(&app, "/tenants/quake-br", &bia).await.1["role"],
        "organizer"
    );

    // Organizer não troca papéis; só o owner.
    assert_eq!(
        put(&app, &role_uri(&caio), &bia, json!({ "role": "organizer" })).await,
        (StatusCode::FORBIDDEN, err("tenant.forbidden"))
    );
    // O papel do owner não muda por aqui, nem por ele mesmo.
    assert_eq!(
        put(&app, &role_uri(&ana), &ana, json!({ "role": "player" })).await,
        (StatusCode::CONFLICT, err("member.is_owner"))
    );
    // Ninguém vira owner por aqui.
    assert_eq!(
        put(&app, &role_uri(&caio), &ana, json!({ "role": "owner" })).await,
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            err("request.invalid_body")
        )
    );
    // Eve existe, mas não é membro deste tenant.
    assert_eq!(
        put(&app, &role_uri(&eve), &ana, json!({ "role": "player" })).await,
        (StatusCode::NOT_FOUND, err("member.not_found"))
    );

    let (status, member) = put(&app, &role_uri(&bia), &ana, json!({ "role": "player" })).await;
    assert_eq!(
        (status, member["role"].clone()),
        (StatusCode::OK, json!("player"))
    );
    assert_eq!(
        get(&app, "/tenants/quake-br/invite", &bia).await,
        (StatusCode::FORBIDDEN, err("tenant.forbidden"))
    );
}

#[tokio::test]
async fn member_edits_own_nickname() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let ana = user(&db, "Ana").await;
    let bia = user(&db, "Bia").await;
    create(&app, &ana, "quake-br").await;
    create(&app, &bia, "da-bia").await;

    let (status, body) = patch(
        &app,
        "/tenants/quake-br/me",
        &ana,
        json!({ "nickname": "  rapha " }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["nickname"], "rapha");
    assert_eq!(body["role"], "owner");
    assert_eq!(
        get(&app, "/tenants/quake-br/members", &ana).await.1[0]["nickname"],
        "rapha"
    );
    // O apelido é por tenant.
    let token = invite(&app, &bia, "da-bia").await;
    assert_eq!(join(&app, &ana, &token).await["tenant"]["nickname"], "Ana");

    for bad in [
        json!(""),
        json!("   "),
        json!("a".repeat(33)),
        json!("a\tb"),
    ] {
        assert_eq!(
            patch(
                &app,
                "/tenants/quake-br/me",
                &ana,
                json!({ "nickname": bad })
            )
            .await,
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                err("member.nickname_invalid")
            ),
            "{bad}"
        );
    }
}

#[tokio::test]
async fn owner_edits_members_nicknames() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let ana = user(&db, "Ana").await;
    let bia = user(&db, "Bia").await;
    let caio = user(&db, "Caio").await;
    let eve = user(&db, "Eve").await;
    create(&app, &ana, "quake-br").await;
    let token = invite(&app, &ana, "quake-br").await;
    join(&app, &bia, &token).await;
    join(&app, &caio, &token).await;
    join(&app, &eve, &token).await;
    let uri = |u: &User| format!("/tenants/quake-br/members/{}/nickname", u.id);

    let (status, member) = put(&app, &uri(&bia), &ana, json!({ "nickname": " Bibia " })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(member["user_id"], bia.id);
    assert_eq!(member["nickname"], "Bibia");
    assert_eq!(
        get(&app, "/tenants/quake-br", &bia).await.1["nickname"],
        "Bibia"
    );
    // O próprio, também por aqui.
    let (status, member) = put(&app, &uri(&ana), &ana, json!({ "nickname": "rapha" })).await;
    assert_eq!(
        (status, member["nickname"].clone()),
        (StatusCode::OK, json!("rapha"))
    );

    // Só o owner: nem o organizer.
    put(
        &app,
        &format!("/tenants/quake-br/members/{}/role", caio.id),
        &ana,
        json!({ "role": "organizer" }),
    )
    .await;
    assert_eq!(
        put(&app, &uri(&bia), &caio, json!({ "nickname": "x" })).await,
        (StatusCode::FORBIDDEN, err("tenant.forbidden"))
    );
    assert_eq!(
        put(&app, &uri(&bia), &ana, json!({ "nickname": " " })).await,
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            err("member.nickname_invalid")
        )
    );
    // Quem saiu não é mais membro, e o apelido dele fica como estava.
    delete(&app, "/tenants/quake-br/me", &eve).await;
    assert_eq!(
        put(&app, &uri(&eve), &ana, json!({ "nickname": "Evinha" })).await,
        (StatusCode::NOT_FOUND, err("member.not_found"))
    );
    let nickname: String =
        sqlx::query_scalar("select nickname from tenant_members where user_id = $1")
            .bind(eve.id)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(nickname, "Eve");
}
