-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).
-- Funções usadas por mais de uma tabela ou chamadas por outras funções.

CREATE OR REPLACE FUNCTION check_game_lineup(game bigint)
 RETURNS void
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from match_games g where g.id = game)
       and (select count(distinct side) from match_game_players where game_id = game) <> 2
    then
        raise exception 'mapa % sem escalação dos dois lados', game
            using errcode = 'check_violation', constraint = 'match_game_players_required';
    end if;
end $function$;

CREATE OR REPLACE FUNCTION check_match_series(t bigint, s smallint, k text)
 RETURNS void
 LANGUAGE plpgsql
AS $function$
declare
    r match_results;
    a_won bigint;
    b_won bigint;
begin
    if exists (select 1 from match_games
               where tournament_id = t and stage = s and match_key = k
               having count(distinct (side_a, side_b)) > 1 or max(number) <> count(*))
    then
        raise exception 'mapas da partida % com lados diferentes ou números fora de ordem', k
            using errcode = 'check_violation', constraint = 'match_games_sequence';
    end if;
    select * into r from match_results
    where tournament_id = t and stage = s and match_key = k;
    if not found then
        return;
    end if;
    if exists (select 1 from match_games
               where tournament_id = t and stage = s and match_key = k
                 and (status <> 'confirmed' or side_a <> r.side_a or side_b <> r.side_b))
    then
        raise exception 'série % decidida com mapa sem confirmar ou de outros lados', k
            using errcode = 'check_violation', constraint = 'match_games_series_decided';
    end if;
    if r.a_wins is null then
        return;
    end if;
    select count(*) filter (where winner = r.side_a), count(*) filter (where winner = r.side_b)
    into a_won, b_won
    from match_games
    where tournament_id = t and stage = s and match_key = k;
    if (r.a_wins, r.b_wins) is distinct from (a_won, b_won) then
        raise exception 'placar da série % diferente do dos mapas', k
            using errcode = 'check_violation', constraint = 'match_results_games_score';
    end if;
end $function$;

CREATE OR REPLACE FUNCTION check_stage_teams(tournament bigint, stage_number smallint)
 RETURNS void
 LANGUAGE plpgsql
AS $function$
declare
    started boolean;
    total integer;
    last_seed integer;
begin
    select s.started_at is not null into started
    from tournament_stages s
    where s.tournament_id = tournament and s.position = stage_number;
    if started is null or stage_number < 2 then
        return;
    end if;
    select count(seed), coalesce(max(seed), 0) into total, last_seed
    from stage_teams where tournament_id = tournament and stage = stage_number;
    if (started and (total < 2 or last_seed <> total)) or (not started and total > 0) then
        raise exception 'seeds da fase % do torneio % fora de 1 a n', stage_number, tournament
            using errcode = 'check_violation', constraint = 'stage_teams_seeds';
    end if;
end $function$;

-- O time tem o capitão entre os jogadores (menos o desistido sem jogadores, que guarda o último), no duelo um jogador só e sem nome, no TDM no máximo o tamanho.
CREATE OR REPLACE FUNCTION check_team(team bigint)
 RETURNS void
 LANGUAGE plpgsql
AS $function$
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
end $function$;

CREATE OR REPLACE FUNCTION check_tenant_deletion_owner(tenant bigint)
 RETURNS void
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from tenants t
               where t.id = tenant and t.deletion_requested_by is not null
                 and not exists (select 1 from tenant_members m
                                 where m.tenant_id = t.id and m.user_id = t.deletion_requested_by
                                   and m.role = 'owner'))
    then
        raise exception 'exclusão do tenant % pedida por quem não é o owner', tenant
            using errcode = 'check_violation', constraint = 'tenants_deletion_by_owner';
    end if;
end $function$;

CREATE OR REPLACE FUNCTION check_tenant_owner(tenant bigint)
 RETURNS void
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from tenants where id = tenant)
       and not exists (select 1 from tenant_members where tenant_id = tenant and role = 'owner')
    then
        raise exception 'tenant % sem owner', tenant
            using errcode = 'check_violation', constraint = 'tenant_members_owner_required';
    end if;
end $function$;

CREATE OR REPLACE FUNCTION check_tournament_map_pool(tournament bigint)
 RETURNS void
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from tournaments where id = tournament and map_mode <> 'off')
       and tournament_longest_series(tournament)
           > (select count(*) from tournament_maps where tournament_id = tournament)
    then
        raise exception 'torneio % com menos mapas no pool que jogos na série', tournament
            using errcode = 'check_violation', constraint = 'tournament_maps_pool_size';
    end if;
end $function$;

CREATE OR REPLACE FUNCTION check_tournament_stage_sequence(tournament bigint)
 RETURNS void
 LANGUAGE plpgsql
AS $function$
begin
    if not exists (select 1 from tournaments where id = tournament) then
        return;
    end if;
    if exists (select 1 from tournament_stages where tournament_id = tournament
               having count(*) <> max(position)) then
        raise exception 'fases do torneio % fora da sequência', tournament
            using errcode = 'check_violation', constraint = 'tournament_stages_sequence';
    end if;
    if exists (select 1 from tournament_stages s
               where s.tournament_id = tournament and s.format = 'elimination'
                 and s.position < (select max(position) from tournament_stages
                                   where tournament_id = tournament)) then
        raise exception 'eliminação antes da última fase do torneio %', tournament
            using errcode = 'check_violation', constraint = 'tournament_stages_elimination_last';
    end if;
    if exists (select 1 from tournament_stages s
               join tournament_stages p
                 on p.tournament_id = s.tournament_id and p.position = s.position - 1
               where s.tournament_id = tournament and s.started_at is not null
                 and p.finished_at is null) then
        raise exception 'fase do torneio % começada sem a anterior terminada', tournament
            using errcode = 'check_violation', constraint = 'tournament_stages_previous_finished';
    end if;
end $function$;

CREATE OR REPLACE FUNCTION check_tournament_stages(tournament bigint)
 RETURNS void
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from tournaments where id = tournament)
       and not exists (select 1 from tournament_stages where tournament_id = tournament)
    then
        raise exception 'torneio % sem fase', tournament
            using errcode = 'check_violation', constraint = 'tournament_stages_required';
    end if;
end $function$;

CREATE OR REPLACE FUNCTION image_released(key text, expires timestamp with time zone)
 RETURNS void
 LANGUAGE sql
AS $function$
    insert into image_deletions (object_key, upload_expires_at)
    values (key, expires)
    on conflict (object_key) do nothing;
$function$;

CREATE OR REPLACE FUNCTION invite_token_not_in_other_table()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    perform pg_advisory_xact_lock(hashtextextended(new.invite_token, 0));
    if (tg_table_name = 'tenants'
        and exists (select 1 from tournaments where invite_token = new.invite_token))
       or (tg_table_name = 'tournaments'
           and exists (select 1 from tenants where invite_token = new.invite_token))
    then
        raise exception 'código de convite % já existe na outra tabela', new.invite_token
            using errcode = 'unique_violation',
                  constraint = tg_table_name || '_invite_token_taken';
    end if;
    return new;
end $function$;

-- Trava o torneio até o fim da transação, para as regras que contam outras linhas dele valerem com escritas simultâneas.
CREATE OR REPLACE FUNCTION lock_tournament(tournament bigint)
 RETURNS void
 LANGUAGE plpgsql
AS $function$
begin
    perform 1 from tournaments where id = tournament for no key update;
end $function$;

CREATE OR REPLACE FUNCTION match_games_lineup_required()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if tg_table_name = 'match_games' then
        perform check_game_lineup(new.id);
    else
        perform check_game_lineup(old.game_id);
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION match_series_changed()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if tg_op <> 'INSERT' then
        perform check_match_series(old.tournament_id, old.stage, old.match_key);
    end if;
    if tg_op <> 'DELETE' then
        perform check_match_series(new.tournament_id, new.stage, new.match_key);
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION path_moved(path text, root text, moved_to text)
 RETURNS text
 LANGUAGE sql
 IMMUTABLE
AS $function$
    select case when path_under(path, root)
                then moved_to || substr(path, length(root) + 1)
                else path end
$function$;

CREATE OR REPLACE FUNCTION path_under(path text, root text)
 RETURNS boolean
 LANGUAGE sql
 IMMUTABLE
AS $function$
    select path = root or starts_with(path, root || '/')
$function$;

CREATE OR REPLACE FUNCTION rating_mark_dirty(t bigint)
 RETURNS void
 LANGUAGE sql
AS $function$
    insert into rating_dirty (tenant_id) select id from tenants where id = t
$function$;

CREATE OR REPLACE FUNCTION rating_source_dirty()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if tg_op = 'DELETE' then
        perform rating_mark_dirty(old.tenant_id);
    else
        perform rating_mark_dirty(new.tenant_id);
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION refuse_deleted_user()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from users where id = new.user_id and deleted_at is not null) then
        raise exception 'conta % excluída', new.user_id
            using errcode = 'check_violation', constraint = tg_argv[0];
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION stage_teams_seeds()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if tg_table_name = 'tournament_stages' then
        perform check_stage_teams(new.tournament_id, new.position);
        return null;
    end if;
    if tg_op <> 'INSERT' then
        perform check_stage_teams(old.tournament_id, old.stage);
    end if;
    if tg_op <> 'DELETE' then
        perform check_stage_teams(new.tournament_id, new.stage);
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION stage_tie_decisions_valid()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
declare
    decision bigint;
    total integer;
    last_position integer;
begin
    if tg_table_name = 'stage_tie_decisions' then
        decision := new.id;
    elsif tg_op = 'DELETE' then
        decision := old.decision_id;
    else
        decision := new.decision_id;
    end if;
    if not exists (select 1 from stage_tie_decisions where id = decision) then
        return null;
    end if;
    select count(*), max(position) into total, last_position
    from stage_tie_decision_teams where decision_id = decision;
    if total < 2 or last_position <> total then
        raise exception 'decisão de empate % sem a ordem de 1 a n', decision
            using errcode = 'check_violation', constraint = 'stage_tie_decisions_order';
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tournament_longest_series(tournament bigint)
 RETURNS integer
 LANGUAGE sql
 STABLE
AS $function$
    select coalesce(max(greatest(best_of, finals_best_of)), 0)::integer
    from tournament_stages
    where tournament_id = tournament
$function$;

CREATE OR REPLACE FUNCTION tournament_map_pool_changed()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if tg_op <> 'INSERT' then
        perform check_tournament_map_pool(old.tournament_id);
    end if;
    if tg_op <> 'DELETE' then
        perform check_tournament_map_pool(new.tournament_id);
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tournament_started(tournament bigint)
 RETURNS boolean
 LANGUAGE sql
 STABLE
AS $function$
    select exists (
        select 1
        from tournaments t
        join tenants n on n.id = t.tenant_id
        where t.id = tournament and t.status in ('in_progress', 'finished'))
$function$;

-- Marca released_at no registro do objeto que entrou na fila de exclusão.
CREATE OR REPLACE FUNCTION upload_released()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    update upload_records set released_at = now()
    where object_key = new.object_key and released_at is null;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION veto_rooms_coherent()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
declare
    room bigint;
    size smallint;
    games smallint;
    mode text;
    actors text;
    maps_count bigint;
begin
    if tg_table_name = 'veto_rooms' then
        room := new.id;
    elsif tg_op = 'DELETE' then
        room := old.room_id;
    else
        room := new.room_id;
    end if;
    select team_size, best_of, map_mode, team_actors into size, games, mode, actors
    from veto_rooms where id = room;
    if not found then
        return null;
    end if;
    if (select count(*) from veto_room_seats
        where room_id = room and position <= size) <> 2 * size
       or (select count(*) from veto_room_seats where room_id = room) <> 2 * size then
        raise exception 'sala de veto % sem % lugares por lado', room, size
            using errcode = 'check_violation', constraint = 'veto_rooms_seats';
    end if;
    if exists (select 1 from veto_room_seats
               where room_id = room
                 and (token is null) <> (actors = 'captain' and position > 1)) then
        raise exception 'sala de veto % com os links incoerentes com quem age', room
            using errcode = 'check_violation', constraint = 'veto_rooms_seat_links';
    end if;
    select count(*) into maps_count from veto_room_maps where room_id = room;
    if (mode = 'veto' and maps_count < games) or (mode = 'off' and maps_count > 0) then
        raise exception 'sala de veto % com o pool incoerente com o modo do mapa', room
            using errcode = 'check_violation', constraint = 'veto_rooms_pool';
    end if;
    return null;
end $function$;
