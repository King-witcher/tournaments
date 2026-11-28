-- Reservas depois do início (TDM) e o time desfalcado como pendência da
-- organização.
--
-- 1. Com o torneio em andamento, um membro ativo entra como reserva: pelo
--    botão (se o torneio deixa, `reserve_signup`) ou pela organização. A
--    inscrição nova não tem time nem check-in e não conta nas vagas (o
--    `participants_capacity` só vale antes do início). Quem saiu do torneio
--    (`dropped_at`) volta a reserva limpando a marca, também só em andamento:
--    encerrado, a inscrição é histórico.
-- 2. O time da chave com menos jogadores ativos que o tamanho espera a
--    organização ("Time desfalcado"). `shorthanded_since` marca que ela já foi
--    avisada (o aviso sai uma vez por desfalque, e sai a marca quando ele
--    acaba); `shorthanded_kept` guarda quantos ativos o time tinha quando a
--    organização escolheu mantê-lo assim: com menos que isso, volta a esperar.
--
-- Sem dados a corrigir: as colunas novas nascem com o padrão (inscrição de
-- reserva ligada) ou nulas, e a regra do trigger só afrouxa o INSERT e
-- recusa o que nenhuma rota fazia (tirar a saída num torneio encerrado).

alter table tournaments
    add column reserve_signup boolean not null default true;

comment on column tournaments.reserve_signup is
    'TDM: com o torneio em andamento, o membro ativo fora dos times entra como reserva pelo botão (a organização adiciona sempre).';

alter table teams
    add column shorthanded_since timestamptz,
    add column shorthanded_kept smallint,
    add constraint teams_shorthanded_kept_check check (shorthanded_kept >= 0);

comment on column teams.shorthanded_since is
    'Desde quando o time da chave está desfalcado com a organização avisada; nulo: não está (ou ela o manteve assim).';
comment on column teams.shorthanded_kept is
    'Jogadores ativos com que a organização manteve o time desfalcado; nulo: não manteve, ou o time se completou.';
comment on constraint teams_shorthanded_kept_check on teams is
    'O número de ativos mantido não é negativo.';

create or replace function participants_frozen_after_start() returns trigger
language plpgsql as $$
begin
    perform lock_tournament(case when tg_op = 'DELETE' then old.tournament_id
                                 else new.tournament_id end);
    if tg_op = 'DELETE' then
        if tournament_started(old.tournament_id) then
            raise exception 'inscrito % de torneio iniciado', old.user_id
                using errcode = 'foreign_key_violation', constraint = 'participants_started_delete';
        end if;
        return old;
    end if;
    if tg_op = 'UPDATE'
       and (new.tenant_id, new.tournament_id, new.user_id)
           is distinct from (old.tenant_id, old.tournament_id, old.user_id)
    then
        raise exception 'torneio e membro do inscrito % não mudam', old.user_id
            using errcode = 'check_violation', constraint = 'participants_identity_immutable';
    end if;
    -- Depois do início, só entra no TDM, sem check-in: já num time (a
    -- substituição) ou, em andamento, sem time (reserva). Check-in não muda,
    -- e quem saiu do torneio só volta a reserva em andamento.
    if tournament_started(new.tournament_id)
       and ((tg_op = 'INSERT'
             and not (new.checked_in_at is null
                      and exists (select 1 from tournaments
                                  where id = new.tournament_id and mode = 'tdm'
                                    and (new.team_id is not null or status = 'in_progress'))))
            or (tg_op = 'UPDATE' and new.checked_in_at is distinct from old.checked_in_at)
            or (tg_op = 'UPDATE' and old.dropped_at is not null and new.dropped_at is null
                and not exists (select 1 from tournaments
                                where id = new.tournament_id and status = 'in_progress')))
    then
        raise exception 'torneio % já começou: inscritos e check-ins congelados',
                new.tournament_id
            using errcode = 'check_violation', constraint = 'participants_started_frozen';
    end if;
    return new;
end $$;

comment on function participants_frozen_after_start() is
    'Depois do início: ninguém sai; entra só no TDM sem check-in (num time, ou reserva em andamento); check-in não muda; a volta de quem saiu do torneio só em andamento.';

-- As ações novas do registro: a reserva que entrou sozinha, a que a
-- organização adicionou, a que saiu sozinha, e o time mantido desfalcado. O
-- check é trocado inteiro (o de 20261229120000_teams_merge, mais as quatro).
alter table audit_events drop constraint audit_events_action;
alter table audit_events add constraint audit_events_action check (action in (
    'account.created', 'account.signed_in', 'account.sign_in_failed',
    'account.session_revoked', 'account.password_set', 'account.password_changed',
    'account.password_removed', 'account.email_changed', 'account.identity_linked',
    'account.identity_unlinked', 'account.profile_changed', 'account.data_exported',
    'account.deletion_scheduled', 'account.deletion_cancelled', 'account.deleted',
    'tenant.created', 'tenant.settings_changed', 'tenant.ownership_transferred',
    'tenant.deletion_scheduled', 'tenant.deletion_cancelled', 'tenant.deleted',
    'member.joined', 'member.left', 'member.removed', 'member.role_changed',
    'member.nickname_changed',
    'invite.rotated',
    'discord.webhook_changed',
    'rating.settings_changed', 'rating.adjusted',
    'tournament.created', 'tournament.settings_changed', 'tournament.translation_changed',
    'tournament.published', 'tournament.unpublished', 'tournament.check_in_opened',
    'tournament.check_in_closed', 'tournament.started', 'tournament.start_undone',
    'tournament.deleted',
    'stage.check_in_opened', 'stage.started', 'stage.start_undone', 'stage.tie_decided',
    'team.drawn', 'team.formation_changed', 'team.roster_changed', 'team.substituted',
    'team.player_removed', 'team.player_left', 'team.merged', 'team.shorthanded_kept',
    'team.seeding_changed',
    'team.withdrew',
    'participant.registered', 'participant.unregistered', 'participant.added',
    'participant.removed', 'participant.checked_in', 'participant.check_in_undone',
    'participant.withdrew', 'participant.reserve_joined', 'participant.reserve_added',
    'participant.reserve_left',
    'match.game_entered', 'match.game_corrected', 'match.game_replayed',
    'match.result_set', 'match.veto_undone', 'match.screenshot_removed',
    'feedback.deleted',
    'scanner.unbanned'));

comment on constraint audit_events_action on audit_events is
    'A ação é do catálogo da API (Action): ação nova pede migration.';
