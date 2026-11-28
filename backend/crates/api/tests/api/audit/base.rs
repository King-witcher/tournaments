//! A base do registro: as três leituras e quem vê cada uma, os nomes lidos
//! na hora, os filtros, o cursor, a retenção e o anonimizar. As duas ações
//! que a base grava (`account.signed_in` no login por senha e
//! `member.role_changed`) servem de exemplo; o resto é das outras frentes.

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use chrono::{Duration, Utc};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

use super::{actions, clear, recorded};
use crate::common::*;
use crate::feedback::superadmin;

const PASSWORD: &str = "senha forte 1";

/// `POST /auth/login` com o navegador e o IP (o cabeçalho do Cloudflare).
async fn login(app: &Router, email: &str, password: &str) -> StatusCode {
    let req = Request::builder()
        .method(Method::POST)
        .uri("/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::USER_AGENT, " Firefox/140 ")
        .header("cf-connecting-ip", "203.0.113.7")
        .body(Body::from(
            json!({ "email": email, "password": password }).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    res.into_body().collect().await.unwrap();
    status
}

async fn tenant_id(db: &PgPool, slug: &str) -> i64 {
    sqlx::query_scalar!("select id from tenants where slug = $1", slug)
        .fetch_one(db)
        .await
        .unwrap()
}

async fn tournament_id(db: &PgPool, slug: &str) -> i64 {
    sqlx::query_scalar!("select id from tournaments where slug = $1", slug)
        .fetch_one(db)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_organization_sees_the_community_and_only_it() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    let caio = organizer(&app, &db, &ana, "Caio").await;
    sqlx::query("delete from audit_events where action <> 'member.role_changed'")
        .execute(&db)
        .await
        .unwrap();
    let root = superadmin(&db, "Root").await;
    let outsider = user(&db, "Zé").await;
    // O nome é lido na hora, pelo apelido na comunidade.
    sqlx::query!(
        "update tenant_members set nickname = 'Aninha' where user_id = $1",
        ana.id
    )
    .execute(&db)
    .await
    .unwrap();
    // O mesmo papel de novo não muda nada nem grava.
    let uri = format!("/tenants/quake-br/members/{}/role", caio.id);
    let (status, _) = put(&app, &uri, &ana, json!({ "role": "organizer" })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(recorded(&db).await.len(), 1);

    let (status, page) = get(&app, "/tenants/quake-br/audit", &caio).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert_eq!(actions(&page), ["member.role_changed"]);
    let item = &page["items"][0];
    assert_eq!(
        (&item["origin"], &item["actor"]),
        (
            &json!("user"),
            &json!({ "user_id": ana.id, "name": "Aninha" })
        )
    );
    assert_eq!(
        item["target"],
        json!({ "type": "user", "id": caio.id, "label": null, "name": "Caio" })
    );
    assert_eq!(
        item["changes"],
        json!({ "role": { "from": "player", "to": "organizer" } })
    );
    assert_eq!(
        item["tenant"],
        json!({ "id": null, "slug": "quake-br", "label": "Tenant quake-br" })
    );
    assert_eq!(
        (&item["tournament"], &item["details"], &item["ip"]),
        (&Value::Null, &json!({}), &Value::Null)
    );
    assert_eq!(page["next_cursor"], Value::Null);

    // Jogador não vê; quem é de fora nem sabe que a comunidade existe.
    let (status, body) = get(&app, "/tenants/quake-br/audit", &bia).await;
    assert_eq!(
        (status, body),
        (StatusCode::FORBIDDEN, err("tenant.forbidden"))
    );
    let (status, body) = get(&app, "/tenants/quake-br/audit", &outsider).await;
    assert_eq!(
        (status, body),
        (StatusCode::NOT_FOUND, err("tenant.not_found"))
    );
    // A administração é só do superadmin, com o 404 sem corpo.
    let (status, body) = get(&app, "/admin/audit", &ana).await;
    assert_eq!((status, body), (StatusCode::NOT_FOUND, Value::Null));

    // Com a exclusão agendada, a leitura continua.
    sqlx::query!(
        "update tenants set deletion_due_at = now() + interval '7 days', deletion_requested_by = $1
         where slug = 'quake-br'",
        ana.id
    )
    .execute(&db)
    .await
    .unwrap();
    let (status, page) = get(&app, "/tenants/quake-br/audit", &ana).await;
    assert_eq!(
        (status, actions(&page)),
        (StatusCode::OK, vec!["member.role_changed"])
    );

    // O superadmin vê tudo, com o nome exibido e o id da comunidade.
    let id = tenant_id(&db, "quake-br").await;
    let (status, page) = get(&app, "/admin/audit", &root).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let item = &page["items"][0];
    assert_eq!(item["actor"]["name"], "Ana");
    assert_eq!(item["tenant"]["id"], id);
    for (query, total) in [
        ("tenant=quake-br".to_owned(), 1),
        ("tenant=arena-sul".to_owned(), 0),
        (format!("tenant_id={id}"), 1),
        (format!("tenant_id={}", id + 1), 0),
    ] {
        let (_, page) = get(&app, &format!("/admin/audit?{query}"), &root).await;
        assert_eq!(actions(&page).len(), total, "{query}");
    }
}

#[tokio::test]
async fn the_account_activity_is_only_the_persons_own() {
    let (db, _lease) = crate::db::test_db().await;
    let state = state(db.clone());
    let app = app_from(state.clone());
    let ana = user(&db, "Ana").await;
    create(&app, &ana, "quake-br").await;
    // O `clear` tira o que o preparo gravou (a conta, a entrada, o convite);
    // a senha errada grava a falha (o que cada caminho grava fica em `account`).
    let rapha = crate::auth::signup(&app, &db, "Rapha", PASSWORD).await;
    join(&app, &rapha, &invite(&app, &ana, "quake-br").await).await;
    clear(&db).await;
    assert_eq!(
        login(&app, "rapha@example.com", "senha errada 1").await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        login(&app, "rapha@example.com", PASSWORD).await,
        StatusCode::OK
    );
    let account: Vec<_> = recorded(&db)
        .await
        .into_iter()
        .filter(|(action, ..)| action.starts_with("account."))
        .collect();
    assert_eq!(
        account.last().unwrap(),
        &(
            "account.signed_in".to_owned(),
            json!({ "method": "password" }),
            json!({})
        )
    );

    let (status, page) = get(&app, "/me/activity", &rapha).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let own = ["account.signed_in", "account.sign_in_failed"];
    assert_eq!(actions(&page), own);
    let item = &page["items"][0];
    assert_eq!(
        (&item["ip"], &item["user_agent"]),
        (&json!("203.0.113.7"), &json!("Firefox/140"))
    );
    assert_eq!(
        item["actor"],
        json!({ "user_id": rapha.id, "name": "Rapha" })
    );
    assert_eq!(
        item["target"],
        json!({ "type": "user", "id": rapha.id, "label": null, "name": "Rapha" })
    );
    assert_eq!(item["tenant"], Value::Null);
    let (_, page) = get(&app, "/me/activity?action=account", &rapha).await;
    assert_eq!(actions(&page).len(), own.len());
    let (_, page) = get(&app, "/me/activity?action=member", &rapha).await;
    assert_eq!(actions(&page).len(), 0);

    // Ninguém mais vê: nem outra conta, nem a organização da comunidade dele.
    let (_, page) = get(&app, "/me/activity", &ana).await;
    assert_eq!(actions(&page).len(), 0);
    let (_, page) = get(&app, "/tenants/quake-br/audit", &ana).await;
    assert_eq!(actions(&page).len(), 0);
    let (_, page) = get(
        &app,
        &format!("/tenants/quake-br/audit?person={}", rapha.id),
        &ana,
    )
    .await;
    assert_eq!(actions(&page).len(), 0);
    let (status, _) = call(&app, Method::GET, "/me/activity", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // O superadmin vê, com o IP; anonimizar a conta tira o nome, mas o IP e o
    // navegador ficam (o rastro).
    let root = superadmin(&db, "Root").await;
    let person = format!("/admin/audit?person={}", rapha.id);
    let (_, page) = get(&app, &person, &root).await;
    assert_eq!(page["items"][0]["ip"], "203.0.113.7");
    sqlx::query!(
        "update users set deletion_due_at = now() + interval '7 days' where id = $1",
        rapha.id
    )
    .execute(&db)
    .await
    .unwrap();
    let tick = api::realtime::tick(&state, Utc::now() + Duration::days(8))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(tick.deleted_accounts, 1);
    let (_, page) = get(&app, &format!("{person}&action=account"), &root).await;
    // O primeiro é a exclusão, do agendador; o seguinte, a entrada com senha.
    assert_eq!(page["items"][0]["action"], "account.deleted");
    let item = &page["items"][1];
    assert_eq!(
        (&item["ip"], &item["user_agent"], &item["actor"]["name"]),
        (&json!("203.0.113.7"), &json!("Firefox/140"), &json!(""))
    );
}

#[tokio::test]
async fn filters_and_pages() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    create_tournament(&app, &ana, duel("copa")).await;
    let tenant = tenant_id(&db, "quake-br").await;
    clear(&db).await;
    let copa = tournament_id(&db, "copa").await;
    // Só os daqui: o que as rotas acima gravaram sai.
    sqlx::query("delete from audit_events")
        .execute(&db)
        .await
        .unwrap();
    // 30 eventos, dois a dois na mesma hora (o id desempata): um terço de
    // torneio, um de membro (o alvo é Bia) e um de convite.
    sqlx::query!(
        r#"insert into audit_events
               (action, origin, actor_id, tenant_id, tenant_label, tournament_id,
                tournament_label, target_type, target_id, created_at)
           select case i % 3 when 0 then 'tournament.settings_changed'
                             when 1 then 'member.joined' else 'invite.rotated' end,
                  'user', $1, $2, 'Quake BR',
                  case when i % 3 = 0 then $3::bigint end,
                  case when i % 3 = 0 then 'Copa' end,
                  case when i % 3 = 1 then 'user' end,
                  case when i % 3 = 1 then $4::bigint end,
                  '2026-01-01T00:00:00Z'::timestamptz + (i / 2) * interval '1 hour'
           from generate_series(0, 29) as i"#,
        ana.id,
        tenant,
        copa,
        bia.id
    )
    .execute(&db)
    .await
    .unwrap();
    let expected: Vec<i64> =
        sqlx::query_scalar!("select id from audit_events order by created_at desc, id desc")
            .fetch_all(&db)
            .await
            .unwrap();

    let ids = |page: &Value| -> Vec<i64> {
        page["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["id"].as_i64().unwrap())
            .collect()
    };
    let (status, first) = get(&app, "/tenants/quake-br/audit", &ana).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    let cursor = first["next_cursor"].as_str().unwrap().to_owned();
    let (_, second) = get(
        &app,
        &format!("/tenants/quake-br/audit?cursor={cursor}"),
        &ana,
    )
    .await;
    assert_eq!(second["next_cursor"], Value::Null);
    assert_eq!([ids(&first), ids(&second)].concat(), expected);
    assert_eq!(ids(&first).len(), 25);

    for (query, total) in [
        ("action=member".to_owned(), 10),
        ("action=member.joined".to_owned(), 10),
        ("action=member.left".to_owned(), 0),
        ("action=tournament".to_owned(), 10),
        ("tournament=copa".to_owned(), 10),
        ("tournament=outra".to_owned(), 0),
        (format!("person={}", bia.id), 10),
        (format!("person={}&action=invite", ana.id), 10),
        // Desde as 5 h, antes das 7 h: as horas 5 e 6, dois eventos cada.
        (
            "from=2026-01-01T05:00:00Z&to=2026-01-01T07:00:00Z".to_owned(),
            4,
        ),
    ] {
        let (status, page) = get(&app, &format!("/tenants/quake-br/audit?{query}"), &ana).await;
        assert_eq!(status, StatusCode::OK, "{query}: {page}");
        assert_eq!(actions(&page).len(), total, "{query}");
    }
    for query in [
        "action=bogus",
        "action=member.bogus",
        "cursor=lixo",
        "from=ontem",
    ] {
        let (status, body) = get(&app, &format!("/tenants/quake-br/audit?{query}"), &ana).await;
        assert_eq!(
            (status, body),
            (StatusCode::BAD_REQUEST, err("request.invalid_query")),
            "{query}"
        );
    }

    // O torneio que já saiu fica com o nome do momento e sem endereço.
    sqlx::query!(
        "insert into audit_events
             (action, origin, actor_id, tenant_id, tenant_label, tournament_id, tournament_label)
         values ('tournament.deleted', 'user', $1, $2, 'Quake BR', $3, 'Copa antiga')",
        ana.id,
        tenant,
        copa + 1000
    )
    .execute(&db)
    .await
    .unwrap();
    let (_, page) = get(
        &app,
        "/tenants/quake-br/audit?action=tournament.deleted",
        &ana,
    )
    .await;
    assert_eq!(
        page["items"][0]["tournament"],
        json!({ "id": null, "slug": null, "label": "Copa antiga" })
    );
    assert_eq!(page["items"][0]["tenant"]["label"], "Quake BR");
}

/// O registro de um torneio: só os eventos dele, na comunidade dele, para a
/// organização; nem o torneio de mesmo slug de outra comunidade, nem um
/// evento com o id dele e outra comunidade, nem a comunidade em si, nem um
/// cursor de outra leitura alargam o escopo.
#[tokio::test]
async fn the_tournament_log_is_only_its_own() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    let caio = organizer(&app, &db, &ana, "Caio").await;
    let duda = user(&db, "Duda").await;
    let outsider = user(&db, "Zé").await;
    create(&app, &duda, "arena-sul").await;
    create_tournament(&app, &ana, duel("copa")).await;
    create_tournament(&app, &ana, duel("liga")).await;
    let (status, body) = post(&app, "/tenants/arena-sul/tournaments", &duda, duel("copa")).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let quake = tenant_id(&db, "quake-br").await;
    let arena = tenant_id(&db, "arena-sul").await;
    let id_in = |tenant: i64, slug: &'static str| {
        let db = db.clone();
        async move {
            sqlx::query_scalar::<_, i64>(
                "select id from tournaments where tenant_id = $1 and slug = $2",
            )
            .bind(tenant)
            .bind(slug)
            .fetch_one(&db)
            .await
            .unwrap()
        }
    };
    let copa = id_in(quake, "copa").await;
    let liga = id_in(quake, "liga").await;
    let arena_copa = id_in(arena, "copa").await;
    sqlx::query("delete from audit_events")
        .execute(&db)
        .await
        .unwrap();
    // (ação, comunidade, torneio, alvo): dois da copa daqui (um com Bia de
    // alvo), um da liga, um da comunidade, um da copa de lá, um com o id da
    // copa daqui e a comunidade de lá, e o contrário (um gravador errado).
    let rows: [(&str, i64, Option<i64>, Option<i64>); 7] = [
        ("tournament.settings_changed", quake, Some(copa), None),
        ("participant.removed", quake, Some(copa), Some(bia.id)),
        ("tournament.settings_changed", quake, Some(liga), None),
        ("invite.rotated", quake, None, None),
        ("tournament.settings_changed", arena, Some(arena_copa), None),
        ("tournament.settings_changed", arena, Some(copa), None),
        ("tournament.deleted", quake, Some(arena_copa), None),
    ];
    for (i, (action, tenant, tournament, target)) in rows.into_iter().enumerate() {
        sqlx::query(
            "insert into audit_events
                 (action, origin, actor_id, tenant_id, tenant_label, tournament_id,
                  tournament_label, target_type, target_id, created_at)
             values ($1, 'user', $2, $3, 'Comunidade', $4,
                     case when $4::bigint is not null then 'Torneio' end,
                     case when $5::bigint is not null then 'user' end, $5,
                     '2026-01-01T00:00:00Z'::timestamptz + $6 * interval '1 hour')",
        )
        .bind(action)
        .bind(ana.id)
        .bind(tenant)
        .bind(tournament)
        .bind(target)
        .bind(i as i32)
        .execute(&db)
        .await
        .unwrap();
    }
    let uri = "/tenants/quake-br/tournaments/copa/audit";
    for who in [&ana, &caio] {
        let (status, page) = get(&app, uri, who).await;
        assert_eq!(status, StatusCode::OK, "{page}");
        assert_eq!(
            actions(&page),
            ["participant.removed", "tournament.settings_changed"]
        );
        for item in page["items"].as_array().unwrap() {
            assert_eq!(item["tournament"]["slug"], "copa");
            assert_eq!(item["tenant"]["slug"], "quake-br");
            assert_eq!(
                (&item["ip"], &item["user_agent"]),
                (&Value::Null, &Value::Null)
            );
        }
        assert_eq!(page["items"][0]["target"]["name"], "Bia");
    }
    let (_, page) = get(&app, "/tenants/arena-sul/tournaments/copa/audit", &duda).await;
    assert_eq!(actions(&page), ["tournament.settings_changed"]);

    // Na comunidade, o mesmo isolamento: nada de lá, e o torneio de lá
    // gravado aqui não mostra o endereço dele.
    let (_, page) = get(&app, "/tenants/quake-br/audit", &ana).await;
    assert_eq!(actions(&page).len(), 5);
    assert_eq!(page["items"][0]["action"], "tournament.deleted");
    assert_eq!(page["items"][0]["tournament"]["slug"], Value::Null);
    for (query, total) in [
        ("tournament=copa".to_owned(), 2),
        (format!("person={}", duda.id), 0),
    ] {
        let (_, page) = get(&app, &format!("/tenants/quake-br/audit?{query}"), &ana).await;
        assert_eq!(actions(&page).len(), total, "{query}");
    }
    let (_, page) = get(&app, "/tenants/arena-sul/audit", &duda).await;
    assert_eq!(actions(&page).len(), 2);

    // Os filtros só estreitam.
    for (query, total) in [
        (format!("person={}", bia.id), 1),
        (format!("person={}", duda.id), 0),
        ("action=participant".to_owned(), 1),
        ("action=invite".to_owned(), 0),
        ("from=2026-01-01T01:00:00Z".to_owned(), 1),
    ] {
        let (status, page) = get(&app, &format!("{uri}?{query}"), &ana).await;
        assert_eq!(status, StatusCode::OK, "{query}: {page}");
        assert_eq!(actions(&page).len(), total, "{query}");
    }
    // O cursor é só posição: um forjado depois de tudo traz os mesmos dois;
    // o filtro de torneio da comunidade não vale aqui (o torneio é o do caminho).
    let forged = format!("{uri}?cursor=4102444800000000-{}", i64::MAX);
    let (status, page) = get(&app, &forged, &ana).await;
    assert_eq!(
        (status, actions(&page).len()),
        (StatusCode::OK, 2),
        "{page}"
    );
    let (status, body) = get(&app, &format!("{uri}?tournament=liga"), &ana).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(actions(&body).len(), 2, "o torneio é o do caminho");

    // Jogador não vê; de fora, nem a comunidade; torneio de outra, não existe.
    let (status, body) = get(&app, uri, &bia).await;
    assert_eq!(
        (status, body),
        (StatusCode::FORBIDDEN, err("tenant.forbidden"))
    );
    let (status, body) = get(&app, uri, &outsider).await;
    assert_eq!(
        (status, body),
        (StatusCode::NOT_FOUND, err("tenant.not_found"))
    );
    let (status, body) = get(&app, "/tenants/arena-sul/tournaments/copa/audit", &ana).await;
    assert_eq!(
        (status, body),
        (StatusCode::NOT_FOUND, err("tenant.not_found"))
    );
    let (status, body) = get(&app, "/tenants/quake-br/tournaments/nada/audit", &ana).await;
    assert_eq!(
        (status, body),
        (StatusCode::NOT_FOUND, err("tournament.not_found"))
    );
    let (status, body) = get(&app, &format!("{uri}?cursor=lixo"), &ana).await;
    assert_eq!(
        (status, body),
        (StatusCode::BAD_REQUEST, err("request.invalid_query"))
    );
}

#[tokio::test]
async fn events_older_than_a_year_go_once_a_day() {
    let (db, _lease) = crate::db::test_db().await;
    let state = state(db.clone());
    let (app, ana, _bia) = quake_br(&db).await;
    let tenant = tenant_id(&db, "quake-br").await;
    clear(&db).await;
    let insert = |days: i32| {
        let db = db.clone();
        async move {
            sqlx::query!(
                "insert into audit_events (action, origin, actor_id, tenant_id, tenant_label, created_at)
                 values ('invite.rotated', 'user', $1, $2, 'Quake BR', now() - make_interval(days => $3))",
                ana.id,
                tenant,
                days
            )
            .execute(&db)
            .await
            .unwrap();
        }
    };
    insert(400).await;
    insert(300).await;
    let now = Utc::now();
    let swept = api::audit::sweep_due(&db, now).await.unwrap();
    let one = api::audit::Sweep {
        deleted: 1,
        ..Default::default()
    };
    assert_eq!(swept, Some(one));
    insert(500).await;
    // Uma vez por dia: antes de um dia, nem olha.
    let swept = api::audit::sweep_due(&db, now + Duration::hours(23))
        .await
        .unwrap();
    assert_eq!(swept, None);
    // Pelo agendador, no dia seguinte.
    let tick = api::realtime::tick(&state, now + Duration::days(1))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(tick.expired_audit_events, 1);
    let (_, page) = get(&app, "/tenants/quake-br/audit", &ana).await;
    assert_eq!(actions(&page), ["invite.rotated"]);
}

/// O front recebe o catálogo tipado: o enum `Action` do OpenAPI tem os
/// códigos, não os nomes das variantes.
#[tokio::test]
async fn the_openapi_lists_the_codes() {
    let (db, _lease) = crate::db::test_db().await;
    let (status, doc) = call(&app(db), Method::GET, "/openapi.json", None, None).await;
    assert_eq!(status, StatusCode::OK);
    let codes = &doc["components"]["schemas"]["Action"]["enum"];
    let codes: Vec<&str> = codes
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    let catalog: Vec<&str> = api::audit::Action::ALL.iter().map(|a| a.code()).collect();
    assert_eq!(codes, catalog);
}
