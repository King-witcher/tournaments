-- Regras que contam ou conferem outras linhas (vagas, tamanho do time, fases,
-- pool de mapas, seeds da fase, quem sai inscrito) não valiam sozinhas sob
-- transações simultâneas: em read committed, cada uma não vê o que a outra
-- ainda não commitou, e as duas passam (duas inscrições na última vaga, por
-- exemplo). A API trava o torneio antes (`find_for_update`), então isso não
-- acontecia por ela; agora o banco também trava, para valer mesmo num caminho
-- que esqueça a trava (docs/decisions/database.md, "Travas").
--
-- Toda escrita em inscritos, times, fases, pool de mapas e times da fase
-- trava a linha do torneio (`for no key update`: não espera quem só aponta
-- para ele, como uma partida nova) no primeiro trigger `before` da tabela,
-- antes de qualquer leitura: a leitura seguinte, já com a trava, vê o que a
-- outra transação commitou. Quem sai do tenant trava os torneios não
-- encerrados dele, na ordem dos ids, como `lifecycle::leave_tournaments`.
-- Para a API, que já trava o torneio antes, é só uma query a mais por linha.
--
-- Dados existentes: nada muda nas linhas; cada função é a versão que valia
-- até aqui, com a trava na primeira linha.

create function lock_tournament(tournament bigint) returns void
language plpgsql as $$
begin
    perform 1 from tournaments where id = tournament for no key update;
end $$;
comment on function lock_tournament(bigint) is
    'Trava o torneio até o fim da transação, para as regras que contam outras linhas dele valerem com escritas simultâneas.';

-- A trava antes da contagem de vagas. É o primeiro trigger `before insert` de
-- participants (o Postgres os chama em ordem alfabética).
create or replace function participants_capacity() returns trigger
language plpgsql as $$
begin
    perform lock_tournament(new.tournament_id);
    if not tournament_started(new.tournament_id)
       and (select count(*) from participants where tournament_id = new.tournament_id)
           >= (select max_participants from tournaments where id = new.tournament_id)
    then
        raise exception 'torneio % lotado', new.tournament_id
            using errcode = 'check_violation', constraint = 'participants_capacity';
    end if;
    return new;
end $$;

-- O primeiro `before update` e `before delete` de participants: troca de
-- time (o tamanho do time, conferido no commit por `check_team`) e saída.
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
    if tournament_started(new.tournament_id)
       and ((tg_op = 'INSERT'
             and not (new.team_id is not null and new.checked_in_at is null
                      and exists (select 1 from tournaments
                                  where id = new.tournament_id and mode = 'tdm')))
            or (tg_op = 'UPDATE' and new.checked_in_at is distinct from old.checked_in_at))
    then
        raise exception 'torneio % já começou: inscritos e check-ins congelados',
                new.tournament_id
            using errcode = 'check_violation', constraint = 'participants_started_frozen';
    end if;
    return new;
end $$;

create or replace function teams_frozen_after_start() returns trigger
language plpgsql as $$
begin
    perform lock_tournament(case when tg_op = 'DELETE' then old.tournament_id
                                 else new.tournament_id end);
    if tg_op = 'DELETE' then
        if tournament_started(old.tournament_id) then
            raise exception 'time % de torneio iniciado', old.id
                using errcode = 'foreign_key_violation', constraint = 'teams_started_delete';
        end if;
        return old;
    end if;
    if tg_op = 'UPDATE'
       and (new.tenant_id, new.tournament_id) is distinct from (old.tenant_id, old.tournament_id)
    then
        raise exception 'torneio do time % não muda', old.id
            using errcode = 'check_violation', constraint = 'teams_identity_immutable';
    end if;
    if tournament_started(new.tournament_id)
       and (tg_op = 'INSERT'
            or new.seed is distinct from old.seed
            or new.rating_at_start is distinct from old.rating_at_start)
    then
        raise exception 'torneio % já começou: times e seeds congelados', new.tournament_id
            using errcode = 'check_violation', constraint = 'teams_started_frozen';
    end if;
    return new;
end $$;

create or replace function tournament_maps_frozen_after_start() returns trigger
language plpgsql as $$
begin
    perform lock_tournament(case when tg_op = 'DELETE' then old.tournament_id
                                 else new.tournament_id end);
    if tg_op <> 'INSERT' and tournament_started(old.tournament_id) then
        raise exception 'pool de mapas do torneio % já iniciado', old.tournament_id
            using errcode = 'check_violation', constraint = 'tournament_maps_started_frozen';
    end if;
    if tg_op <> 'DELETE' and tournament_started(new.tournament_id) then
        raise exception 'pool de mapas do torneio % já iniciado', new.tournament_id
            using errcode = 'check_violation', constraint = 'tournament_maps_started_frozen';
    end if;
    if tg_op = 'DELETE' then
        return old;
    end if;
    return new;
end $$;

create or replace function tournament_stages_frozen_after_start() returns trigger
language plpgsql as $$
begin
    perform lock_tournament(case when tg_op = 'DELETE' then old.tournament_id
                                 else new.tournament_id end);
    if tg_op = 'DELETE' then
        if tournament_started(old.tournament_id)
           and (old.started_at is not null or old.position = 1)
        then
            raise exception 'fase % de torneio iniciado', old.id
                using errcode = 'foreign_key_violation', constraint = 'tournament_stages_started_delete';
        end if;
        return old;
    end if;
    if tg_op = 'INSERT' then
        if tournament_started(new.tournament_id) then
            raise exception 'torneio % já começou: fase nova não entra', new.tournament_id
                using errcode = 'check_violation', constraint = 'tournament_stages_started_frozen';
        end if;
        return new;
    end if;
    if tournament_started(old.tournament_id)
       and (old.started_at is not null or old.position = 1)
       and (new.tournament_id, new.position, new.format, new.best_of, new.finals_best_of,
            new.bracket, new.grand_final_reset, new.rounds, new.tiebreakers, new.final_tie,
            new.advance, new.check_in)
           is distinct from
           (old.tournament_id, old.position, old.format, old.best_of, old.finals_best_of,
            old.bracket, old.grand_final_reset, old.rounds, old.tiebreakers, old.final_tie,
            old.advance, old.check_in)
    then
        raise exception 'torneio % já começou: fase % congelada', old.tournament_id, old.position
            using errcode = 'check_violation', constraint = 'tournament_stages_started_frozen';
    end if;
    return new;
end $$;

-- Check-in e seeds das fases ligadas: o check-in lê se a fase começou, e o
-- início lê quem fez check-in.
create or replace function stage_teams_guard() returns trigger
language plpgsql as $$
declare
    opened timestamptz;
    started timestamptz;
begin
    perform lock_tournament(case when tg_op = 'DELETE' then old.tournament_id
                                 else new.tournament_id end);
    if tg_op = 'DELETE' then
        if tournament_started(old.tournament_id)
           and exists (select 1 from tournament_stages
                       where tournament_id = old.tournament_id and position = old.stage
                         and started_at is not null)
        then
            raise exception 'time % da fase % já começada', old.team_id, old.stage
                using errcode = 'foreign_key_violation', constraint = 'stage_teams_started_delete';
        end if;
        return old;
    end if;
    if tg_op = 'UPDATE'
       and (new.tenant_id, new.tournament_id, new.stage, new.team_id)
           is distinct from (old.tenant_id, old.tournament_id, old.stage, old.team_id)
    then
        raise exception 'o time e a fase da linha % não mudam', old.team_id
            using errcode = 'check_violation', constraint = 'stage_teams_identity_immutable';
    end if;
    select s.check_in_opened_at, s.started_at into opened, started
    from tournament_stages s
    where s.tournament_id = new.tournament_id and s.position = new.stage;
    if ((tg_op = 'INSERT' and new.seed is not null)
        or (tg_op = 'UPDATE' and new.seed is distinct from old.seed))
       and started is not null
    then
        raise exception 'fase % já começou: seeds congelados', new.stage
            using errcode = 'check_violation', constraint = 'stage_teams_seed_frozen';
    end if;
    if ((tg_op = 'INSERT' and new.checked_in_at is not null)
        or (tg_op = 'UPDATE' and new.checked_in_at is distinct from old.checked_in_at))
       and (started is not null or opened is null)
    then
        raise exception 'check-in da fase % fechado', new.stage
            using errcode = 'check_violation', constraint = 'stage_teams_check_in_closed';
    end if;
    if tg_op = 'INSERT' and not (
        (new.stage = 2 and exists (select 1 from teams t
                                   where t.tournament_id = new.tournament_id
                                     and t.id = new.team_id and t.seed is not null))
        or (new.stage > 2 and exists (select 1 from stage_teams p
                                      where p.tournament_id = new.tournament_id
                                        and p.stage = new.stage - 1
                                        and p.team_id = new.team_id and p.seed is not null)))
    then
        raise exception 'o time % não jogou a fase anterior à %', new.team_id, new.stage
            using errcode = 'check_violation', constraint = 'stage_teams_previous';
    end if;
    return new;
end $$;

-- Quem sai inscrito num torneio que não começou: a inscrição simultânea trava
-- o torneio (participants_capacity) e a saída espera por ela, ou o contrário.
create or replace function tenant_members_leave_guard() returns trigger
language plpgsql as $$
begin
    perform 1 from tournaments
    where tenant_id = new.tenant_id and status <> 'finished'
    order by id
    for no key update;
    if exists (select 1 from participants
               where tenant_id = new.tenant_id and user_id = new.user_id
                 and not tournament_started(tournament_id))
    then
        raise exception 'membro % sai inscrito em torneio que não começou', new.user_id
            using errcode = 'check_violation', constraint = 'tenant_members_left_registered';
    end if;
    return new;
end $$;
