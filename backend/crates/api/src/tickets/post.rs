//! Escrever num chamado: abrir (o título, a descrição como primeira mensagem
//! e, pelo "Relatar problema" da série, a série) e responder. Os textos e as
//! imagens são conferidos antes (as imagens no bucket, fora da transação); a
//! transação confere os limites, grava, põe as imagens na mensagem e emite.

use axum::http::StatusCode;
use chrono::{Duration, Utc};
use sqlx::PgConnection;

use super::{
    changes::{self, Changed, What},
    db::{self, PendingImage},
    images,
    policy::Actor,
    types::TicketPath,
};
use crate::{
    AppState,
    audit::{self, UploadKind},
    auth::AccountAudit,
    matches,
    shared::{
        ApiError,
        text::{clean_long_text, clean_text},
    },
    tenants::TenantMember,
    tournaments::{StoredTournament, TournamentId, find_visible},
};

/// Os limites, constantes de `handlers`.
#[derive(Clone, Copy)]
pub struct Limits {
    pub title: usize,
    pub body: usize,
    pub images: u8,
    pub open_per_person: i64,
    pub messages_per_hour: i64,
}

/// Uma mensagem já conferida: o texto limpo, os uploads, na ordem, e de onde
/// veio o pedido (para o rastro dos uploads).
pub struct Post {
    pub body: String,
    pub images: Vec<i64>,
    pub from: AccountAudit,
}

impl Post {
    /// Erros: 422 `ticket.body_invalid` `{max}` (vazio, longo ou com
    /// caractere de controle), `ticket.too_many_images` `{max}`.
    pub fn check(
        body: &str,
        images: &[i64],
        from: AccountAudit,
        limits: Limits,
    ) -> Result<Self, ApiError> {
        let invalid = || {
            ApiError::invalid("ticket.body_invalid")
                .with_params([("max", i64::try_from(limits.body).unwrap_or(i64::MAX))])
        };
        let body = clean_long_text(body, limits.body, "ticket.body_invalid")?;
        if body.is_empty() {
            return Err(invalid());
        }
        if images.len() > usize::from(limits.images) {
            return Err(ApiError::invalid("ticket.too_many_images")
                .with_params([("max", i64::from(limits.images))]));
        }
        Ok(Self {
            body,
            images: images.to_vec(),
            from,
        })
    }
}

/// O título limpo. Erro: 422 `ticket.title_invalid` `{max}`.
pub fn title(raw: &str, limits: Limits) -> Result<String, ApiError> {
    clean_text(raw, limits.title, "ticket.title_invalid")
        .map_err(|e| e.with_params([("max", i64::try_from(limits.title).unwrap_or(i64::MAX))]))
}

/// 429 `ticket.too_many_messages` `{max}` para quem não é da organização e já
/// escreveu o máximo nesta hora.
async fn check_rate(
    conn: &mut PgConnection,
    member: &TenantMember,
    actor: Actor,
    limits: Limits,
) -> Result<(), ApiError> {
    if actor.staff {
        return Ok(());
    }
    let since = Utc::now() - Duration::hours(1);
    if db::messages_since(conn, member.tenant, actor.user_id, since).await?
        >= limits.messages_per_hour
    {
        return Err(
            ApiError::new(StatusCode::TOO_MANY_REQUESTS, "ticket.too_many_messages")
                .with_params([("max", limits.messages_per_hour)]),
        );
    }
    Ok(())
}

/// 409 `ticket.too_many_open` `{max}` com `user` já no máximo de chamados
/// abertos no torneio.
pub async fn check_open(
    conn: &mut PgConnection,
    t: &StoredTournament,
    user: i64,
    limits: Limits,
) -> Result<(), ApiError> {
    if db::open_by(conn, t.id, user).await? >= limits.open_per_person {
        return Err(ApiError::conflict("ticket.too_many_open")
            .with_params([("max", limits.open_per_person)]));
    }
    Ok(())
}

/// O torneio visível e os uploads de `post` conferidos no bucket. Erro: 503
/// `ticket.images_not_configured` com imagens e sem o bucket.
async fn prepare(
    state: &AppState,
    member: &TenantMember,
    slug: &str,
    post: &Post,
) -> Result<(StoredTournament, Vec<PendingImage>), ApiError> {
    let mut conn = state.db.acquire().await?;
    let t = find_visible(&mut conn, member, slug).await?;
    drop(conn);
    if post.images.is_empty() {
        return Ok((t, Vec::new()));
    }
    let storage = state
        .storage
        .as_ref()
        .ok_or(super::handlers::NOT_CONFIGURED)?;
    let owner = (member.tenant, t.id);
    let found = images::verify(&state.db, storage, owner, member.user.id, &post.images).await?;
    Ok((t, found))
}

/// Grava a mensagem com as imagens, e quem as enviou, de onde, no rastro
/// (`audit::record_uploads`). Erro: 422 `ticket.image_not_found` se outro
/// pedido usou uma delas no meio.
async fn write(
    conn: &mut PgConnection,
    member: &TenantMember,
    (tournament, ticket): (TournamentId, i64),
    by_author: bool,
    post: &Post,
    images: &[PendingImage],
) -> Result<(), ApiError> {
    let id = db::insert_message(
        conn,
        member.tenant,
        ticket,
        member.user.id,
        by_author,
        &post.body,
    )
    .await?;
    if images.is_empty() {
        return Ok(());
    }
    let ids: Vec<i64> = images.iter().map(|i| i.id).collect();
    if db::attach(conn, &ids, id).await? != images.len() as u64 {
        return Err(ApiError::invalid("ticket.image_not_found"));
    }
    let uploads: Vec<audit::Upload> = images
        .iter()
        .map(|i| audit::Upload {
            user_id: member.user.id,
            kind: UploadKind::Ticket,
            object_key: &i.object_key,
            content_type: i.content_type.mime(),
            size: i.size,
            tenant: Some(member.tenant.get()),
            tournament: Some(tournament.get()),
        })
        .collect();
    audit::record_uploads(conn, post.from.client(), &uploads).await?;
    Ok(())
}

/// A série `key` do torneio, como fica no chamado (a fase e a partida no
/// banco). Erro: 422 `ticket.match_not_found`.
async fn series(
    conn: &mut PgConnection,
    member: &TenantMember,
    slug: &str,
    key: &str,
) -> Result<(i16, String), ApiError> {
    match matches::match_games(conn, member, slug, key).await {
        Ok(m) => Ok((m.stage, m.key)),
        Err(e) if e.status == StatusCode::NOT_FOUND => {
            Err(ApiError::invalid("ticket.match_not_found"))
        }
        Err(e) => Err(e),
    }
}

/// Abre o chamado e devolve o número dele.
pub async fn open(
    state: &AppState,
    member: &TenantMember,
    slug: &str,
    title: &str,
    key: Option<&str>,
    post: Post,
    limits: Limits,
) -> Result<i32, ApiError> {
    let (t, uploads) = prepare(state, member, slug, &post).await?;
    let actor = Actor::of(member);
    let mut tx = state.db.begin().await?;
    // Os pedidos da mesma pessoa contam os limites um de cada vez.
    db::lock_person(&mut tx, member.tenant, actor.user_id).await?;
    let series = match key {
        Some(key) => Some(series(&mut tx, member, slug, key).await?),
        None => None,
    };
    check_open(&mut tx, &t, actor.user_id, limits).await?;
    check_rate(&mut tx, member, actor, limits).await?;
    let number = db::next_number(&mut tx, member.tenant, t.id).await?;
    let new = db::NewRow {
        tenant: member.tenant,
        tournament: t.id,
        number,
        title,
        author: actor.user_id,
        series: series.as_ref().map(|(stage, key)| (*stage, key.as_str())),
    };
    let id = db::insert(&mut tx, new).await?;
    write(&mut tx, member, (t.id, id), true, &post, &uploads).await?;
    let address = t.address();
    let changed = Changed {
        tenant: member.tenant,
        tournament: &address,
        number,
        title,
        author: Some(actor.user_id),
    };
    let notice = Some((What::Opened, actor.user_id, member.nickname.as_str()));
    changes::changed(&mut tx, &changed, notice, None).await?;
    tx.commit().await?;
    Ok(number)
}

/// Responde o chamado aberto. Erros: 404 `ticket.not_found` (também o de
/// outra pessoa), 409 `ticket.closed`.
pub async fn reply(
    state: &AppState,
    member: &TenantMember,
    path: &TicketPath,
    post: Post,
    limits: Limits,
) -> Result<(), ApiError> {
    let (t, uploads) = prepare(state, member, &path.tournament, &post).await?;
    let actor = Actor::of(member);
    let mut tx = state.db.begin().await?;
    let ticket = db::lock(&mut tx, member.tenant, t.id, path.ticket)
        .await?
        .filter(|k| actor.sees(&k.state()))
        .ok_or(super::handlers::NOT_FOUND)?;
    if !ticket.is_open() {
        return Err(ApiError::conflict("ticket.closed"));
    }
    db::lock_person(&mut tx, member.tenant, actor.user_id).await?;
    check_rate(&mut tx, member, actor, limits).await?;
    let by_author = actor.is_author(&ticket.state());
    write(
        &mut tx,
        member,
        (t.id, ticket.id),
        by_author,
        &post,
        &uploads,
    )
    .await?;
    let what = if by_author {
        What::AuthorReplied
    } else {
        What::StaffReplied
    };
    let address = t.address();
    let changed = ticket.changed(member.tenant, &address);
    if !by_author {
        changes::answered(&mut tx, &changed).await?;
    }
    let notice = Some((what, actor.user_id, member.nickname.as_str()));
    changes::changed(&mut tx, &changed, notice, ticket.assignee_id).await?;
    tx.commit().await?;
    Ok(())
}
