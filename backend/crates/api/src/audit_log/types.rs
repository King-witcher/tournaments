use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::{IntoParams, ToSchema};

use crate::audit::{Action, Origin, TargetType};

/// Filtros de `GET /me/activity`.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ActivityQuery {
    /// Um código (`account.signed_in`) ou um domínio inteiro (`account`).
    pub action: Option<String>,
    /// Desde (UTC, inclusive).
    pub from: Option<DateTime<Utc>>,
    /// Antes de (UTC, exclusive).
    pub to: Option<DateTime<Utc>>,
    /// O `next_cursor` da página anterior.
    pub cursor: Option<String>,
}

/// Filtros de `GET /tenants/{slug}/audit`.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TenantAuditQuery {
    /// Id de uma pessoa: o que ela fez e o que fizeram com ela (quem agiu ou
    /// o alvo).
    pub person: Option<i64>,
    /// Um código (`tournament.settings_changed`) ou um domínio inteiro
    /// (`tournament`).
    pub action: Option<String>,
    /// Slug de um torneio da comunidade (um que já saiu não acha nada).
    pub tournament: Option<String>,
    /// Desde (UTC, inclusive).
    pub from: Option<DateTime<Utc>>,
    /// Antes de (UTC, exclusive).
    pub to: Option<DateTime<Utc>>,
    /// O `next_cursor` da página anterior.
    pub cursor: Option<String>,
}

/// Filtros de `GET /tenants/{slug}/tournaments/{tournament}/audit`: os da
/// comunidade, sem o torneio, que é o do caminho.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TournamentAuditQuery {
    /// Id de uma pessoa: o que ela fez e o que fizeram com ela (quem agiu ou
    /// o alvo).
    pub person: Option<i64>,
    /// Um código (`match.game_entered`) ou um domínio inteiro (`match`).
    pub action: Option<String>,
    /// Desde (UTC, inclusive).
    pub from: Option<DateTime<Utc>>,
    /// Antes de (UTC, exclusive).
    pub to: Option<DateTime<Utc>>,
    /// O `next_cursor` da página anterior.
    pub cursor: Option<String>,
}

/// Filtros de `GET /admin/audit`.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AdminAuditQuery {
    /// Slug de uma comunidade que existe.
    pub tenant: Option<String>,
    /// Id de uma comunidade, também de uma que já saiu (o `tenant.id` de um
    /// evento).
    pub tenant_id: Option<i64>,
    /// Id de um torneio, também de um que já saiu (o `tournament.id` de um
    /// evento).
    pub tournament_id: Option<i64>,
    /// Id de uma pessoa: quem agiu ou o alvo.
    pub person: Option<i64>,
    /// Um código ou um domínio inteiro.
    pub action: Option<String>,
    /// Desde (UTC, inclusive).
    pub from: Option<DateTime<Utc>>,
    /// Antes de (UTC, exclusive).
    pub to: Option<DateTime<Utc>>,
    /// O `next_cursor` da página anterior.
    pub cursor: Option<String>,
}

/// Uma pessoa, com o nome de agora: na comunidade, o apelido dela; na
/// conta e na administração, o nome exibido.
#[derive(Serialize, ToSchema, Debug)]
pub struct AuditPerson {
    pub user_id: i64,
    /// Vazio: o marcador de conta excluída.
    pub name: String,
}

/// A comunidade ou o torneio do evento.
#[derive(Serialize, ToSchema, Debug)]
pub struct AuditScope {
    /// O id interno: só em `/admin/audit` (o filtro `tenant_id` ou
    /// `tournament_id`), nulo nas outras.
    pub id: Option<i64>,
    /// O endereço de agora; nulo se já saiu.
    pub slug: Option<String>,
    /// O nome no momento do evento.
    pub label: String,
}

/// Sobre o que foi a ação.
#[derive(Serialize, ToSchema, Debug)]
pub struct AuditTarget {
    #[serde(rename = "type")]
    pub kind: TargetType,
    /// Nulo quando o alvo não é linha de tabela (a série: a chave vai em
    /// `details.match_key`).
    pub id: Option<i64>,
    /// O nome no momento (nunca o de uma pessoa).
    pub label: Option<String>,
    /// Pessoa (`type` `user`): o nome de agora, como em `AuditPerson`
    /// (vazio: conta excluída).
    pub name: Option<String>,
}

#[derive(Serialize, ToSchema, Debug)]
pub struct AuditEvent {
    pub id: i64,
    pub action: Action,
    pub origin: Origin,
    pub created_at: DateTime<Utc>,
    /// Quem agiu; nulo com `origin` `system` e quando não se sabe quem foi
    /// (`account.sign_in_failed`).
    pub actor: Option<AuditPerson>,
    /// Um superadmin agia como `actor`, personificando a conta.
    pub impersonated: bool,
    /// Quem personificava: só em `/admin/audit` (nas outras, só
    /// `impersonated`: a administração do site, sem o nome).
    pub impersonator: Option<AuditPerson>,
    pub tenant: Option<AuditScope>,
    pub tournament: Option<AuditScope>,
    pub target: Option<AuditTarget>,
    /// O que a ação precisa além do alvo (método de login, provedor, idioma...).
    #[schema(value_type = Object)]
    pub details: Value,
    /// `{ "<campo>": { "from": .., "to": .. } }` só com o que mudou; `{}` no
    /// lugar dos valores: mudou, sem mostrar (texto longo, imagem).
    #[schema(value_type = Object)]
    pub changes: Value,
    /// Só nos eventos de conta, em `/me/activity` e `/admin/audit`; nulos
    /// depois de a conta ser excluída.
    pub ip: Option<String>,
    pub user_agent: Option<String>,
}

/// Um time citado pelo id num evento, como ele está agora.
#[derive(Serialize, ToSchema, Debug)]
pub struct AuditTeam {
    /// O nome de agora; nulo no time sem nome.
    pub name: Option<String>,
    /// O nome de agora do capitão (como em `AuditPerson`; vazio: conta
    /// excluída), para o time sem nome ("Time de {capitão}").
    pub captain: String,
    /// Time de um jogador só (duelo): sem nome, ele se chama pelo jogador.
    pub solo: bool,
}

#[derive(Serialize, ToSchema, Debug)]
pub struct AuditPage {
    /// Do mais novo ao mais antigo, 25 por página.
    pub items: Vec<AuditEvent>,
    /// O `cursor` da página seguinte; nulo na última.
    pub next_cursor: Option<String>,
    /// O nome de agora de cada pessoa citada pelo id em `details` e
    /// `changes` dos eventos da página (quem saiu e entrou, o capitão, os
    /// jogadores de cada time da formação), pelo id, como em `AuditPerson`
    /// (vazio: conta excluída).
    pub people: BTreeMap<i64, String>,
    /// Cada time citado pelo id em `details` e `changes` (os da formação, a
    /// ordem da chave, o time de onde alguém veio) e o time alvo, pelo id. O
    /// time que não existe mais fica de fora: a formação guarda o nome que ele
    /// tinha.
    pub teams: BTreeMap<i64, AuditTeam>,
}
