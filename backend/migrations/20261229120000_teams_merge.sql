-- Juntar times e trazer jogador de outro time no TDM em andamento. A
-- organização pode levar a outro time todos os jogadores de um time que
-- desistiu (na substituição, ou ao juntar dois times, em que o outro desiste
-- na mesma transação), e o time desistido fica sem ninguém. Ele continua na
-- chave e na lista com a marca "desistiu": a escalação dos mapas que jogou
-- fica em `match_game_players`, que aponta para os inscritos, não para o
-- time.
--
-- O time sem jogadores mantém o capitão que tinha por último (inscrito do
-- torneio, agora em outro time ou sem time): é quem dá o nome "Time de
-- {capitão}" ao time sem nome, como na chave até aqui, e a chave estrangeira
-- do capitão continua valendo sem coluna nula. Só o time desistido fica
-- vazio: o time ativo nunca perde o último jogador na comunidade (a API
-- recusa), e antes do início o time vazio some.
--
-- Sem dados a corrigir: até aqui nenhum time ficava sem jogadores (o capitão
-- era sempre do time).

-- O capitão é do time, menos no time desistido sem jogadores.
create or replace function check_team(team bigint) returns void
language plpgsql as $$
declare
    t record;
    members integer;
begin
    select tm.id, tm.tournament_id, tm.captain, tm.name, tm.withdrawn_at, tr.mode, tr.team_size
      into t
      from teams tm
      join tournaments tr on tr.id = tm.tournament_id
     where tm.id = team;
    if not found then
        return;
    end if;
    members := (select count(*) from participants
                where tournament_id = t.tournament_id and team_id = t.id);
    if not (t.mode = 'tdm' and members = 0 and t.withdrawn_at is not null)
       and not exists (select 1 from participants
                       where tournament_id = t.tournament_id and user_id = t.captain
                         and team_id = t.id)
    then
        raise exception 'o capitão % não é do time %', t.captain, team
            using errcode = 'check_violation', constraint = 'teams_captain_member';
    end if;
    if t.mode = 'duel' and (t.name is not null or members <> 1) then
        raise exception 'time % do duelo sem ser de um jogador só, sem nome', team
            using errcode = 'check_violation', constraint = 'teams_duel_solo';
    end if;
    if t.mode = 'tdm' and members > t.team_size then
        raise exception 'time % com % jogadores (o máximo é %)', team, members, t.team_size
            using errcode = 'check_violation', constraint = 'teams_tdm_size';
    end if;
end $$;

comment on function check_team(bigint) is
    'O time tem o capitão entre os jogadores (menos o desistido sem jogadores, que guarda o último), no duelo um jogador só e sem nome, no TDM no máximo o tamanho.';

-- Capitão de um time só, entre os que não desistiram. O capitão do time
-- vazio (desistido) pode estar em outro time e virar capitão dele; nos times
-- com jogadores, o capitão é do time e cada inscrito tem um time só, então
-- não há dois de qualquer jeito.
drop index teams_captain_key;
create unique index teams_captain_key on teams (tournament_id, captain)
    where withdrawn_at is null;

comment on index teams_captain_key is
    'Capitão de um time só entre os que não desistiram.';

-- A ação nova do registro: juntar dois times (alvo o que fica). O check é
-- trocado inteiro (o `Action` da API, o de 20261229104500, com
-- `team.player_left`, e a ação nova depois dele).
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
    'team.player_removed', 'team.player_left', 'team.merged', 'team.seeding_changed',
    'team.withdrew',
    'participant.registered', 'participant.unregistered', 'participant.added',
    'participant.removed', 'participant.checked_in', 'participant.check_in_undone',
    'participant.withdrew',
    'match.game_entered', 'match.game_corrected', 'match.game_replayed',
    'match.result_set', 'match.veto_undone', 'match.screenshot_removed',
    'feedback.deleted',
    'scanner.unbanned'));

comment on constraint audit_events_action on audit_events is
    'A ação é do catálogo da API (Action): ação nova pede migration.';
