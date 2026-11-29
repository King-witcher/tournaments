//! SQL do que espera a organização: uma query por lista, de todas as
//! comunidades em que `user` é organizer ou owner ativo, com o nome das
//! traduções de cada torneio na mesma linha.

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::types::{
    ContestedGame, PendingTicket, PendingTies, PendingTournament, ShorthandedTeam, StageDue,
    StartDue,
};
use crate::{
    shared::{ApiError, Locale},
    tournaments::{NameTranslation, TournamentStatus},
};

/// Os mapas contestados dos torneios das comunidades que `user` organiza, do
/// contestado há mais tempo ao mais recente. Mapa contestado só existe em
/// partida pronta de torneio em andamento: o `settle` anula os que deixam de
/// valer, e desfazer o início apaga todos.
pub async fn contested(db: &PgPool, user: i64) -> Result<Vec<ContestedGame>, ApiError> {
    sqlx::query!(
        r#"select te.slug as tenant_slug, te.name as tenant_name, t.slug, t.name,
                  coalesce((select array_agg(tr.locale order by tr.locale)
                            from tournament_translations tr where tr.tournament_id = t.id),
                           '{}') as "translation_locales!",
                  coalesce((select array_agg(tr.name order by tr.locale)
                            from tournament_translations tr where tr.tournament_id = t.id),
                           '{}') as "translation_names!",
                  coalesce(s.bracket = 'single', false) as "single!",
                  g.stage, g.match_key, g.number, mp.name as "map?", c.nickname as "contested_by?",
                  r.nickname as "reported_by?", g.contested_at as "contested_at!"
           from tenant_members m
           join tenants te on te.id = m.tenant_id
           join tournaments t on t.tenant_id = m.tenant_id
           join match_games g on g.tournament_id = t.id
           join tournament_stages s on s.tournament_id = g.tournament_id and s.position = g.stage
           left join maps mp on mp.id = g.map_id
           left join tenant_members c on c.tenant_id = g.tenant_id and c.user_id = g.contested_by
           left join tenant_members r on r.tenant_id = g.tenant_id and r.user_id = g.reported_by
           where m.user_id = $1 and m.left_at is null and m.role in ('organizer', 'owner')
             and g.status = 'contested'
           order by g.contested_at, g.id"#,
        user
    )
    .fetch_all(db)
    .await?
    .into_iter()
    .map(|r| {
        Ok(ContestedGame {
            tournament: PendingTournament {
                tenant_slug: r.tenant_slug,
                tenant_name: r.tenant_name,
                slug: r.slug,
                name: r.name,
                translations: translations(r.translation_locales, r.translation_names)?,
            },
            key: crate::matches::MatchKey {
                stage: r.stage,
                local: r.match_key,
            }
            .public(),
            single: r.single,
            game: r.number,
            map: r.map,
            contested_by: r.contested_by,
            reported_by: r.reported_by,
            contested_at: r.contested_at,
        })
    })
    .collect()
}

/// Os torneios das comunidades que `user` organiza que estão na inscrição ou
/// no check-in com o início marcado já passado em `now` (`Schedule::start_due`),
/// do início mais antigo.
pub async fn start_due(
    db: &PgPool,
    user: i64,
    now: DateTime<Utc>,
) -> Result<Vec<StartDue>, ApiError> {
    sqlx::query!(
        r#"select te.slug as tenant_slug, te.name as tenant_name, t.slug, t.name,
                  coalesce((select array_agg(tr.locale order by tr.locale)
                            from tournament_translations tr where tr.tournament_id = t.id),
                           '{}') as "translation_locales!",
                  coalesce((select array_agg(tr.name order by tr.locale)
                            from tournament_translations tr where tr.tournament_id = t.id),
                           '{}') as "translation_names!",
                  t.status, t.starts_at as "starts_at!", t.check_in,
                  (select count(*) from participants p
                   where p.tournament_id = t.id) as "registered!",
                  (select count(*) from participants p
                   where p.tournament_id = t.id and p.checked_in_at is not null) as "checked_in!"
           from tenant_members m
           join tenants te on te.id = m.tenant_id
           join tournaments t on t.tenant_id = m.tenant_id
           where m.user_id = $1 and m.left_at is null and m.role in ('organizer', 'owner')
             and t.status in ('registration', 'check_in') and t.starts_at <= $2
           order by t.starts_at, t.id"#,
        user,
        now
    )
    .fetch_all(db)
    .await?
    .into_iter()
    .map(|r| {
        Ok(StartDue {
            tournament: PendingTournament {
                tenant_slug: r.tenant_slug,
                tenant_name: r.tenant_name,
                slug: r.slug,
                name: r.name,
                translations: translations(r.translation_locales, r.translation_names)?,
            },
            status: TournamentStatus::from_db(&r.status)?,
            starts_at: r.starts_at,
            has_check_in: r.check_in,
            registered: r.registered,
            checked_in: r.checked_in,
        })
    })
    .collect()
}

/// Os torneios das comunidades que `user` organiza que esperam a organização
/// numa fase, na mesma query: com um empate do fim da fase esperando a
/// decisão dela (`stage_pending_ties`, só em torneio em andamento), e com uma
/// fase pronta para iniciar (a anterior terminou e ela não começou, em
/// torneio em andamento). Cada lista, do que espera há mais tempo.
pub async fn waiting_stages(
    db: &PgPool,
    user: i64,
) -> Result<(Vec<PendingTies>, Vec<StageDue>), ApiError> {
    let rows = sqlx::query!(
        r#"select te.slug as tenant_slug, te.name as tenant_name, t.slug, t.name,
                  coalesce((select array_agg(tr.locale order by tr.locale)
                            from tournament_translations tr where tr.tournament_id = t.id),
                           '{}') as "translation_locales!",
                  coalesce((select array_agg(tr.name order by tr.locale)
                            from tournament_translations tr where tr.tournament_id = t.id),
                           '{}') as "translation_names!",
                  w.stage as "stage?", w.since as "since!"
           from tenant_members m
           join tenants te on te.id = m.tenant_id
           join tournaments t on t.tenant_id = m.tenant_id
           join lateral (
               select null::smallint as stage, min(pt.since) as since
               from stage_pending_ties pt where pt.tournament_id = t.id
               having count(*) > 0
               union all
               select s.position, p.finished_at
               from tournament_stages s
               join tournament_stages p
                 on p.tournament_id = s.tournament_id and p.position = s.position - 1
               where s.tournament_id = t.id and s.started_at is null
                 and p.finished_at is not null
           ) w on true
           where m.user_id = $1 and m.left_at is null and m.role in ('organizer', 'owner')
             -- Empate pendente e fase por iniciar só há em andamento.
             and t.status = 'in_progress'
           order by w.since, t.id"#,
        user
    )
    .fetch_all(db)
    .await?;
    let mut ties = Vec::new();
    let mut stages = Vec::new();
    for r in rows {
        let tournament = PendingTournament {
            tenant_slug: r.tenant_slug,
            tenant_name: r.tenant_name,
            slug: r.slug,
            name: r.name,
            translations: translations(r.translation_locales, r.translation_names)?,
        };
        match r.stage.and_then(|s| u16::try_from(s).ok()) {
            Some(stage) => stages.push(StageDue {
                tournament,
                stage,
                since: r.since,
            }),
            None => ties.push(PendingTies {
                tournament,
                since: r.since,
            }),
        }
    }
    Ok((ties, stages))
}

/// Os times desfalcados dos TDM em andamento das comunidades que `user`
/// organiza (o critério de `teams::lineup_changed`): na chave, sem
/// desistência, com série a jogar, com menos jogadores ativos que o tamanho e
/// abaixo do que a organização manteve, se manteve. Do avisado há mais tempo; os sem aviso
/// (ainda não chegou ao despachante) no fim.
pub async fn shorthanded(db: &PgPool, user: i64) -> Result<Vec<ShorthandedTeam>, ApiError> {
    sqlx::query!(
        r#"select te.slug as tenant_slug, te.name as tenant_name, t.slug, t.name,
                  coalesce((select array_agg(tr.locale order by tr.locale)
                            from tournament_translations tr where tr.tournament_id = t.id),
                           '{}') as "translation_locales!",
                  coalesce((select array_agg(tr.name order by tr.locale)
                            from tournament_translations tr where tr.tournament_id = t.id),
                           '{}') as "translation_names!",
                  x.id as team, x.name as "team_name?", coalesce(c.nickname, '') as "captain!",
                  a.active as "active!", t.team_size,
                  (select count(*) from participants r
                   join tenant_members rm on rm.tenant_id = r.tenant_id and rm.user_id = r.user_id
                   where r.tournament_id = t.id and r.team_id is null and r.dropped_at is null
                     and rm.left_at is null) as "reserves!",
                  x.shorthanded_since as since
           from tenant_members m
           join tenants te on te.id = m.tenant_id
           join tournaments t on t.tenant_id = m.tenant_id
           join teams x on x.tournament_id = t.id
           left join tenant_members c on c.tenant_id = x.tenant_id and c.user_id = x.captain
           cross join lateral (
               select count(*) as active from participants p
               join tenant_members pm on pm.tenant_id = p.tenant_id and pm.user_id = p.user_id
               where p.tournament_id = x.tournament_id and p.team_id = x.id and pm.left_at is null
           ) a
           where m.user_id = $1 and m.left_at is null and m.role in ('organizer', 'owner')
             and t.status = 'in_progress' and t.mode = 'tdm'
             and x.seed is not null and x.withdrawn_at is null and x.bracket_done_at is null
             and a.active < t.team_size
             and (x.shorthanded_kept is null or a.active < x.shorthanded_kept)
           order by x.shorthanded_since nulls last, x.id"#,
        user
    )
    .fetch_all(db)
    .await?
    .into_iter()
    .map(|r| {
        Ok(ShorthandedTeam {
            tournament: PendingTournament {
                tenant_slug: r.tenant_slug,
                tenant_name: r.tenant_name,
                slug: r.slug,
                name: r.name,
                translations: translations(r.translation_locales, r.translation_names)?,
            },
            team: r.team,
            name: r.team_name,
            captain: r.captain,
            active: r.active,
            team_size: i32::from(r.team_size),
            reserves: r.reserves,
            since: r.since,
        })
    })
    .collect()
}

/// Os chamados abertos das comunidades que `user` organiza que esperam por
/// ele: sem ninguém da organização ativa assumido, ou assumidos por ele com a
/// última mensagem de quem abriu ou reabertos por quem abriu depois dela. Os que ele mesmo abriu ficam de fora. Do que
/// espera há mais tempo (a última mensagem) ao mais recente.
pub async fn tickets(db: &PgPool, user: i64) -> Result<Vec<PendingTicket>, ApiError> {
    sqlx::query!(
        r#"select te.slug as tenant_slug, te.name as tenant_name, t.slug, t.name,
                  coalesce((select array_agg(tr.locale order by tr.locale)
                            from tournament_translations tr where tr.tournament_id = t.id),
                           '{}') as "translation_locales!",
                  coalesce((select array_agg(tr.name order by tr.locale)
                            from tournament_translations tr where tr.tournament_id = t.id),
                           '{}') as "translation_names!",
                  k.number, k.title, au.nickname as "author?", (a.user_id is not null) as "assigned!",
                  coalesce(k.author_reopened_at > lm.created_at, false) as "reopened!",
                  greatest(lm.created_at, k.author_reopened_at) as "since!"
           from tenant_members m
           join tenants te on te.id = m.tenant_id
           join tournaments t on t.tenant_id = m.tenant_id
           join tickets k on k.tournament_id = t.id
           left join tenant_members au on au.tenant_id = k.tenant_id and au.user_id = k.author_id
           left join tenant_members a on a.tenant_id = k.tenant_id and a.user_id = k.assignee_id
                and a.left_at is null and a.role in ('organizer', 'owner')
           cross join lateral (select x.created_at, x.by_author from ticket_messages x
                               where x.ticket_id = k.id order by x.id desc limit 1) lm
           where m.user_id = $1 and m.left_at is null and m.role in ('organizer', 'owner')
             and k.status = 'open' and k.author_id is distinct from $1
             and (a.user_id is null
                  or (a.user_id = $1
                      and (lm.by_author or k.author_reopened_at > lm.created_at)))
           order by greatest(lm.created_at, k.author_reopened_at), k.id"#,
        user
    )
    .fetch_all(db)
    .await?
    .into_iter()
    .map(|r| {
        Ok(PendingTicket {
            tournament: PendingTournament {
                tenant_slug: r.tenant_slug,
                tenant_name: r.tenant_name,
                slug: r.slug,
                name: r.name,
                translations: translations(r.translation_locales, r.translation_names)?,
            },
            number: r.number,
            title: r.title,
            author: r.author,
            assigned_to_me: r.assigned,
            reopened: r.reopened,
            since: r.since,
        })
    })
    .collect()
}

fn translations(
    locales: Vec<String>,
    names: Vec<String>,
) -> Result<Vec<NameTranslation>, ApiError> {
    locales
        .iter()
        .zip(names)
        .map(|(locale, name)| {
            Ok(NameTranslation {
                locale: Locale::from_db(locale)?,
                name,
            })
        })
        .collect()
}
