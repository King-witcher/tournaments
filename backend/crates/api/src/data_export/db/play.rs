//! O que é de uma comunidade: participação, rating, torneios, séries,
//! partidas, veto, capturas de tela e chamados. Toda linha leva o nome da
//! comunidade e do torneio, para o registro se explicar sozinho.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use crate::data_export::types::{
    ExportGame, ExportMatch, ExportMatchEvent, ExportRatingChange, ExportTicket, ExportTournament,
    ExportVetoChoice,
};

/// Um membro, com o rating (nulo sem partida que conte).
pub struct CommunityRow {
    pub name: String,
    pub url: String,
    pub role: String,
    pub nickname: String,
    pub joined_at: DateTime<Utc>,
    pub left_at: Option<DateTime<Utc>>,
    pub removed: bool,
    pub rating: Option<i32>,
    pub games: Option<i32>,
    pub wins: Option<i32>,
    pub losses: Option<i32>,
    pub last_game_at: Option<DateTime<Utc>>,
}

/// `web` é o endereço do site, para o link de cada comunidade.
pub async fn communities(
    conn: &mut PgConnection,
    user: i64,
    web: &str,
) -> Result<Vec<CommunityRow>, sqlx::Error> {
    sqlx::query_as!(
        CommunityRow,
        r#"select tn.name, $2 || '/' || tn.slug as "url!", m.role, m.nickname, m.joined_at,
                  m.left_at, m.removed_by is not null as "removed!",
                  r.rating as "rating?", r.games as "games?", r.wins as "wins?",
                  r.losses as "losses?", r.last_game_at
           from tenant_members m
           join tenants tn on tn.id = m.tenant_id
           left join ratings r on r.tenant_id = m.tenant_id and r.user_id = m.user_id
           where m.user_id = $1
           order by m.joined_at, tn.id"#,
        user,
        web
    )
    .fetch_all(conn)
    .await
}

pub async fn rating_history(
    conn: &mut PgConnection,
    user: i64,
) -> Result<Vec<ExportRatingChange>, sqlx::Error> {
    sqlx::query_as!(
        ExportRatingChange,
        r#"select tn.name as community, h.at, h.delta, h.rating_after, h.won,
                  a.reason as "adjustment_reason?"
           from rating_history h
           join tenants tn on tn.id = h.tenant_id
           left join rating_adjustments a on a.tenant_id = h.tenant_id and a.id = h.adjustment_id
           where h.user_id = $1
           order by tn.id, h.seq"#,
        user
    )
    .fetch_all(conn)
    .await
}

pub async fn tournaments(
    conn: &mut PgConnection,
    user: i64,
    web: &str,
) -> Result<Vec<ExportTournament>, sqlx::Error> {
    sqlx::query_as!(
        ExportTournament,
        r#"select tn.name as community, t.name as tournament,
                  $2 || '/' || tn.slug || '/' || t.slug as "url!", t.status,
                  p.registered_at, p.checked_in_at, tm.name as "team?",
                  coalesce(tm.captain = p.user_id, false) as "captain!",
                  tm.withdrawn_at as "withdrawn_at?"
           from participants p
           join tournaments t on t.id = p.tournament_id
           join tenants tn on tn.id = p.tenant_id
           left join teams tm on tm.tournament_id = p.tournament_id and tm.id = p.team_id
           where p.user_id = $1
           order by p.registered_at, t.id"#,
        user,
        web
    )
    .fetch_all(conn)
    .await
}

/// As séries do time dela em cada torneio (o de agora: quem saiu de um time
/// não leva as séries dele).
pub async fn matches(conn: &mut PgConnection, user: i64) -> Result<Vec<ExportMatch>, sqlx::Error> {
    sqlx::query_as!(
        ExportMatch,
        r#"select tn.name as community, t.name as tournament, r.stage, r.match_key as match_key,
                  r.best_of, coalesce(ot.name, nullif(om.nickname, '')) as opponent, r.status,
                  case when r.side_a = p.team_id then r.a_wins else r.b_wins end as your_maps,
                  case when r.side_a = p.team_id then r.b_wins else r.a_wins end as opponent_maps,
                  r.winner = p.team_id as won
           from participants p
           join match_results r on r.tournament_id = p.tournament_id
                               and p.team_id in (r.side_a, r.side_b)
           join tournaments t on t.id = p.tournament_id
           join tenants tn on tn.id = p.tenant_id
           join teams ot on ot.tournament_id = r.tournament_id
                        and ot.id = case when r.side_a = p.team_id then r.side_b else r.side_a end
           left join tenant_members om on om.tenant_id = ot.tenant_id and om.user_id = ot.captain
           where p.user_id = $1
           order by r.reported_at, r.id"#,
        user
    )
    .fetch_all(conn)
    .await
}

/// As partidas em que ela jogou, do lado dela.
pub async fn games(conn: &mut PgConnection, user: i64) -> Result<Vec<ExportGame>, sqlx::Error> {
    sqlx::query_as!(
        ExportGame,
        r#"select tn.name as community, t.name as tournament, g.stage, g.match_key as match_key,
                  g.number, mp.name as "map?", g.status,
                  case when gp.side = 'a' then g.a_frags else g.b_frags end as your_frags,
                  case when gp.side = 'a' then g.b_frags else g.a_frags end as opponent_frags,
                  g.winner = case when gp.side = 'a' then g.side_a else g.side_b end as "won!",
                  g.reported_at,
                  coalesce(g.reported_by = $1, false) as "reported_by_you!",
                  coalesce(g.contested_by = $1, false) as "contested_by_you!",
                  case when g.contested_by = $1 then g.contest_comment end as contest_comment
           from match_game_players gp
           join match_games g on g.id = gp.game_id
           join tournaments t on t.id = g.tournament_id
           join tenants tn on tn.id = g.tenant_id
           left join maps mp on mp.id = g.map_id
           where gp.user_id = $1
           order by g.reported_at, g.id"#,
        user
    )
    .fetch_all(conn)
    .await
}

pub async fn match_history(
    conn: &mut PgConnection,
    user: i64,
) -> Result<Vec<ExportMatchEvent>, sqlx::Error> {
    sqlx::query_as!(
        ExportMatchEvent,
        r#"select tn.name as community, t.name as tournament, e.stage, e.match_key as match_key,
                  e.game, e.kind, e.comment, e.created_at as at
           from match_events e
           join tournaments t on t.id = e.tournament_id
           join tenants tn on tn.id = e.tenant_id
           where e.actor = $1
           order by e.created_at, e.id"#,
        user
    )
    .fetch_all(conn)
    .await
}

/// O que ela fez no veto e os campeões escolhidos para ela.
pub async fn veto_choices(
    conn: &mut PgConnection,
    user: i64,
) -> Result<Vec<ExportVetoChoice>, sqlx::Error> {
    sqlx::query_as!(
        ExportVetoChoice,
        r#"select tn.name as community, t.name as tournament, v.stage, v.match_key as match_key,
                  v.game, v.kind, mp.name as "map?", c.name as "champion?", v.created_at as at
           from match_veto_events v
           join tournaments t on t.id = v.tournament_id
           join tenants tn on tn.id = v.tenant_id
           left join maps mp on mp.id = v.map_id
           left join champions c on c.id = v.champion_id
           where v.actor = $1 or v.player_id = $1
           order by v.created_at, v.id"#,
        user
    )
    .fetch_all(conn)
    .await
}

/// Uma captura de tela enviada, com o nome no bucket privado.
pub struct ScreenshotRow {
    pub community: String,
    pub tournament: String,
    /// Os endereços de agora, para o nome do arquivo na cópia.
    pub community_slug: String,
    pub tournament_slug: String,
    pub stage: i16,
    pub match_key: String,
    pub game: i16,
    pub uploaded_at: DateTime<Utc>,
    pub object_key: String,
    pub content_type: String,
    pub size: i32,
}

/// As que entraram num mapa (o envio pela metade não conta).
pub async fn screenshots(
    conn: &mut PgConnection,
    user: i64,
) -> Result<Vec<ScreenshotRow>, sqlx::Error> {
    sqlx::query_as!(
        ScreenshotRow,
        r#"select tn.name as community, t.name as tournament, tn.slug as community_slug,
                  t.slug as tournament_slug, s.stage, s.match_key as match_key,
                  s.number as game, s.created_at as uploaded_at, s.object_key, s.content_type,
                  s.size
           from match_screenshots s
           join tournaments t on t.id = s.tournament_id
           join tenants tn on tn.id = s.tenant_id
           where s.uploaded_by = $1 and s.attached_at is not null
           order by s.created_at, s.id"#,
        user
    )
    .fetch_all(conn)
    .await
}

/// Os chamados que ela abriu.
pub async fn tickets(conn: &mut PgConnection, user: i64) -> Result<Vec<ExportTicket>, sqlx::Error> {
    sqlx::query_as!(
        ExportTicket,
        r#"select tn.name as community, t.name as tournament, k.number, k.title, k.status,
                  k.created_at as opened_at, k.closed_at
           from tickets k
           join tournaments t on t.id = k.tournament_id
           join tenants tn on tn.id = k.tenant_id
           where k.author_id = $1
           order by k.created_at, k.id"#,
        user
    )
    .fetch_all(conn)
    .await
}

/// Uma mensagem que ela escreveu num chamado, com as imagens (o nome no
/// bucket, o tipo e o tamanho de cada uma, na mesma ordem).
pub struct TicketMessageRow {
    pub community: String,
    pub tournament: String,
    pub community_slug: String,
    pub tournament_slug: String,
    pub ticket: i32,
    pub at: DateTime<Utc>,
    pub text: String,
    pub image_keys: Vec<String>,
    pub image_types: Vec<String>,
    pub image_sizes: Vec<i32>,
}

/// Também nos chamados dos outros, quando ela organiza.
pub async fn ticket_messages(
    conn: &mut PgConnection,
    user: i64,
) -> Result<Vec<TicketMessageRow>, sqlx::Error> {
    sqlx::query_as!(
        TicketMessageRow,
        r#"select tn.name as community, t.name as tournament, tn.slug as community_slug,
                  t.slug as tournament_slug, k.number as ticket,
                  m.created_at as at, m.body as text,
                  array(select i.object_key from ticket_images i
                        where i.tenant_id = m.tenant_id and i.message_id = m.id
                        order by i.id) as "image_keys!",
                  array(select i.content_type from ticket_images i
                        where i.tenant_id = m.tenant_id and i.message_id = m.id
                        order by i.id) as "image_types!",
                  array(select i.size from ticket_images i
                        where i.tenant_id = m.tenant_id and i.message_id = m.id
                        order by i.id) as "image_sizes!"
           from ticket_messages m
           join tickets k on k.tenant_id = m.tenant_id and k.id = m.ticket_id
           join tournaments t on t.id = k.tournament_id
           join tenants tn on tn.id = k.tenant_id
           where m.author_id = $1
           order by m.created_at, m.id"#,
        user
    )
    .fetch_all(conn)
    .await
}
