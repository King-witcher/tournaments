//! O rastro que fica depois da exclusão de conta, só para a administração do
//! site (por SQL; nenhuma rota o lê): o registro selado de quem a conta era
//! (`deleted_accounts`, gravado por `seal_account` antes de anonimizar) e quem
//! enviou cada arquivo registrado, quando e de onde (`upload_records`, por
//! `record_uploads` na transação que registra o upload). O banco marca a saída
//! do arquivo (`released_at`) quando o objeto entra numa fila de exclusão. A
//! retenção (1 ano, respeitando `legal_holds`) vai na passada diária de
//! `db::sweep_due`. Decisões em `docs/decisions/deletion.md`, "Rastro depois
//! da exclusão".

use std::net::IpAddr;

use serde_json::{Value, json};
use sqlx::PgConnection;

/// O que o upload é (`upload_records.kind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadKind {
    Avatar,
    Logo,
    TenantCover,
    TournamentCover,
    Rules,
    Screenshot,
    Ticket,
    Feedback,
}

impl UploadKind {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Avatar => "avatar",
            Self::Logo => "logo",
            Self::TenantCover => "tenant_cover",
            Self::TournamentCover => "tournament_cover",
            Self::Rules => "rules",
            Self::Screenshot => "screenshot",
            Self::Ticket => "ticket",
            Self::Feedback => "feedback",
        }
    }
}

/// Um upload registrado agora. O endereço da comunidade e do torneio é lido
/// na gravação.
pub struct Upload<'a> {
    pub user_id: i64,
    pub kind: UploadKind,
    pub object_key: &'a str,
    /// O tipo MIME.
    pub content_type: &'a str,
    pub size: i32,
    pub tenant: Option<i64>,
    pub tournament: Option<i64>,
}

/// De onde veio o pedido que registra.
#[derive(Debug, Clone, Copy, Default)]
pub struct Client<'a> {
    pub ip: Option<IpAddr>,
    /// O navegador, já cortado no tamanho da sessão.
    pub user_agent: Option<&'a str>,
}

/// Grava a proveniência dos uploads, na transação que os registra (uma ida ao
/// banco). Um objeto já gravado fica como estava.
pub async fn record_uploads(
    conn: &mut PgConnection,
    client: Client<'_>,
    uploads: &[Upload<'_>],
) -> Result<(), sqlx::Error> {
    if uploads.is_empty() {
        return Ok(());
    }
    let rows: Vec<Value> = uploads
        .iter()
        .map(|u| {
            json!({
                "user_id": u.user_id,
                "kind": u.kind.code(),
                "object_key": u.object_key,
                "content_type": u.content_type,
                "size": u.size,
                "tenant_id": u.tenant,
                "tournament_id": u.tournament,
            })
        })
        .collect();
    sqlx::query!(
        r#"insert into upload_records
               (user_id, kind, object_key, content_type, size, ip, user_agent,
                tenant_id, tenant_slug, tournament_id, tournament_slug)
           select u.user_id, u.kind, u.object_key, u.content_type, u.size,
                  ($2::text)::inet, $3, u.tenant_id, te.slug, u.tournament_id, t.slug
           from jsonb_to_recordset($1::jsonb)
                as u(user_id bigint, kind text, object_key text, content_type text,
                     size integer, tenant_id bigint, tournament_id bigint)
           left join tenants te on te.id = u.tenant_id
           left join tournaments t on t.id = u.tournament_id and t.tenant_id = u.tenant_id
           on conflict (object_key) do nothing"#,
        Value::Array(rows),
        client.ip.map(|ip| ip.to_string()),
        client.user_agent,
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Grava o registro selado da conta `user_id`, ainda não anonimizada: email,
/// nome, foto, logins (provedor e id), se tinha senha, os apelidos em todas as
/// comunidades e a criação, guardados por 1 ano. Na transação da exclusão,
/// antes de qualquer coisa ser apagada.
pub async fn seal_account(conn: &mut PgConnection, user_id: i64) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"insert into deleted_accounts
               (user_id, email, display_name, avatar_key, avatar_url, identities, had_password,
                nicknames, account_created_at, keep_until)
           select u.id, u.email, u.display_name, u.avatar_key, u.avatar_url,
                  coalesce((select jsonb_agg(jsonb_build_object(
                                'provider', i.provider,
                                'provider_user_id', i.provider_user_id,
                                'linked_at', i.created_at) order by i.provider)
                            from user_identities i where i.user_id = u.id), '[]'::jsonb),
                  exists (select 1 from password_credentials p where p.user_id = u.id),
                  coalesce((select jsonb_agg(jsonb_build_object(
                                'tenant_id', m.tenant_id,
                                'tenant_slug', te.slug,
                                'tenant_name', te.name,
                                'nickname', m.nickname,
                                'role', m.role,
                                'joined_at', m.joined_at,
                                'left_at', m.left_at) order by m.joined_at, m.tenant_id)
                            from tenant_members m join tenants te on te.id = m.tenant_id
                            where m.user_id = u.id), '[]'::jsonb),
                  u.created_at, now() + interval '1 year'
           from users u
           where u.id = $1 and u.deleted_at is null"#,
        user_id
    )
    .execute(conn)
    .await?;
    Ok(())
}
