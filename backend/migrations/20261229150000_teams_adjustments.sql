-- Ajustes dos times no TDM em andamento: o nome do time desistido não muda
-- mais, o time sem série a jogar não fica desfalcado e o mapa novo numa
-- série do time desistido que ficou vazio tem escalação.
--
-- 1. O time desistido guarda o capitão que tinha ao desistir: é quem dá o
-- nome "Time de {capitão}" ao time sem nome próprio, na chave, na
-- classificação e nos avisos, mesmo depois de o capitão ir para outro time
-- (substituição ou juntar) ou de o time ficar sem ninguém. A API não passa
-- mais a capitania de um time desistido; aqui, o capitão do desistido pode
-- estar fora dele (em outro time, sem time ou fora do torneio, sempre
-- inscrito: a chave estrangeira continua valendo).
--
-- Dados existentes: o capitão gravado de cada time desistido é o de agora,
-- e é o que fica (o mesmo nome da tela de hoje). Nada a corrigir.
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
    if not (t.mode = 'tdm' and t.withdrawn_at is not null)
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
    'O time tem o capitão entre os jogadores (menos o TDM desistido, que guarda o de quando desistiu), no duelo um jogador só e sem nome, no TDM no máximo o tamanho.';

-- 2. O time da chave sem série a jogar (eliminado, ou com as séries dele na
-- fase todas decididas e sem fase seguinte por vir) não espera a
-- organização por estar desfalcado. Quem sabe é a chave (o `engine`, pelo
-- replay); a API grava a marca quando ela muda, na transação que muda a
-- chave, como o fim da fase em `tournament_stages.finished_at`, para a
-- pendência e o aviso do desfalque não refazerem a chave. Começa nula em
-- todo time: os torneios em andamento ganham a marca na próxima mudança da
-- chave (até lá, como hoje).
alter table teams
    add column bracket_done_at timestamptz,
    add constraint teams_bracket_done_seeded
        check (bracket_done_at is null or seed is not null);

comment on column teams.bracket_done_at is
    'Desde quando o time da chave não tem mais série a jogar no torneio em andamento (eliminado, ou com tudo jogado na fase e sem fase seguinte por vir); nulo: ainda joga.';
comment on constraint teams_bracket_done_seeded on teams is
    'Só o time da chave fica sem série a jogar.';

-- 3. A escalação de um lado é quem está no time e na comunidade (se ninguém
-- está na comunidade, todos). O time desistido que deu todos os jogadores a
-- outros times não tem ninguém: o mapa lançado ou corrigido pela
-- organização numa série dele leva a escalação do último mapa que ele jogou,
-- da mesma série antes (o de número maior) e, sem nenhum nela, do torneio
-- (o mais recente). Quem jogou aquele mapa pelo time é quem jogaria este; o
-- mapa conta para o rating deles, pelo time de então. Fica de fora quem foi
-- para o time do outro lado do mapa (joga por ele). Se o time nunca jogou um
-- mapa, ou se não sobra ninguém, não há escalação: o mapa é recusado na hora
-- (`match_games_lineup_unknown`).
create or replace function match_games_lineup() returns trigger
language plpgsql as $$
declare
    s record;
    source record;
    copied integer;
begin
    if tg_op = 'UPDATE' then
        if (new.side_a, new.side_b) = (old.side_a, old.side_b) then
            return null;
        end if;
        delete from match_game_players where game_id = new.id;
    end if;
    for s in select * from (values ('a', new.side_a), ('b', new.side_b)) as v (side, team) loop
        if exists (select 1 from participants
                   where tournament_id = new.tournament_id and team_id = s.team) then
            insert into match_game_players (tenant_id, tournament_id, game_id, side, user_id)
            select new.tenant_id, new.tournament_id, new.id, s.side, p.user_id
            from participants p
            join tenant_members m on m.tenant_id = p.tenant_id and m.user_id = p.user_id
            where p.tournament_id = new.tournament_id and p.team_id = s.team
              and (m.left_at is null
                   or not exists (select 1 from participants o
                                  join tenant_members om on om.tenant_id = o.tenant_id
                                                        and om.user_id = o.user_id
                                  where o.tournament_id = new.tournament_id
                                    and o.team_id = s.team and om.left_at is null));
            continue;
        end if;
        select g.id, case when g.side_a = s.team then 'a' else 'b' end as side
          into source
          from match_games g
         where g.tournament_id = new.tournament_id and g.id <> new.id
           and s.team in (g.side_a, g.side_b)
           and exists (select 1 from match_game_players x where x.game_id = g.id)
         order by (g.stage = new.stage and g.match_key = new.match_key) desc,
                  case when g.stage = new.stage and g.match_key = new.match_key
                       then g.number end desc nulls last,
                  g.id desc
         limit 1;
        copied := 0;
        if found then
            -- Quem foi para o time do outro lado joga por ele.
            insert into match_game_players (tenant_id, tournament_id, game_id, side, user_id)
            select new.tenant_id, new.tournament_id, new.id, s.side, x.user_id
            from match_game_players x
            where x.game_id = source.id and x.side = source.side
              and not exists (select 1 from participants q
                              where q.tournament_id = new.tournament_id
                                and q.user_id = x.user_id
                                and q.team_id = case s.side when 'a' then new.side_b
                                                            else new.side_a end);
            get diagnostics copied = row_count;
        end if;
        if copied = 0 then
            raise exception 'time % sem jogadores e sem mapa jogado: sem escalação no mapa %',
                    s.team, new.id
                using errcode = 'check_violation', constraint = 'match_games_lineup_unknown';
        end if;
    end loop;
    return null;
end $$;

comment on function match_games_lineup() is
    'A escalação do mapa: quem está no time e na comunidade (ninguém nela: todos); no time sem jogadores, a do último mapa que ele jogou (sem nenhum, recusa).';

-- Quem entra na escalação é do time daquele lado agora ou, no time sem
-- jogadores, jogou por ele num mapa do torneio.
create or replace function match_game_players_guard() returns trigger
language plpgsql as $$
declare
    team bigint;
begin
    if tg_op = 'UPDATE' then
        raise exception 'a escalação do mapa % não muda', old.game_id
            using errcode = 'check_violation', constraint = 'match_game_players_immutable';
    end if;
    select case new.side when 'a' then g.side_a else g.side_b end into team
      from match_games g
     where g.id = new.game_id and g.tournament_id = new.tournament_id;
    if not exists (select 1 from participants p
                   where p.tournament_id = new.tournament_id and p.user_id = new.user_id
                     and p.team_id = team)
       and (exists (select 1 from participants p
                    where p.tournament_id = new.tournament_id and p.team_id = team)
            or not exists (select 1 from match_game_players x
                           join match_games o on o.id = x.game_id
                           where o.tournament_id = new.tournament_id and o.id <> new.game_id
                             and x.user_id = new.user_id
                             and x.side = case when o.side_a = team then 'a'
                                               when o.side_b = team then 'b' end))
    then
        raise exception 'jogador % fora do time do lado % do mapa %', new.user_id, new.side,
                new.game_id
            using errcode = 'check_violation', constraint = 'match_game_players_team';
    end if;
    return new;
end $$;

comment on function match_game_players_guard() is
    'A escalação não muda, e quem entra é do time do lado (no time sem jogadores, jogou por ele antes).';
