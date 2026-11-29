-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table match_games (
    id bigint generated always as identity not null,
    tenant_id bigint not null,
    tournament_id bigint not null,
    stage smallint not null,
    match_key text not null,
    number smallint not null,
    side_a bigint not null,
    side_b bigint not null,
    winner bigint not null,
    map_id bigint,
    a_frags smallint,
    b_frags smallint,
    status text not null,
    reported_side text,
    reported_by bigint,
    reported_at timestamp with time zone default now() not null,
    confirm_by timestamp with time zone,
    contested_by bigint,
    contested_at timestamp with time zone,
    contest_comment text,
    confirmed_via text,
    confirmed_by bigint,
    confirmed_at timestamp with time zone,
    contest_notify_at timestamp with time zone,
    contest_map_id bigint,
    contest_a_frags smallint,
    contest_b_frags smallint,
    constraint match_games_pkey PRIMARY KEY (id),
    constraint match_games_tournament_id_id_key UNIQUE (tournament_id, id),
    constraint match_games_tournament_id_stage_match_key_map_id_key UNIQUE (tournament_id, stage, match_key, map_id),
    constraint match_games_tournament_id_stage_match_key_number_key UNIQUE (tournament_id, stage, match_key, number),
    constraint match_games_confirmed_by_fkey FOREIGN KEY (confirmed_by) REFERENCES users(id) ON DELETE SET NULL,
    constraint match_games_contest_map_id_fkey FOREIGN KEY (contest_map_id) REFERENCES maps(id),
    constraint match_games_contested_by_fkey FOREIGN KEY (contested_by) REFERENCES users(id) ON DELETE SET NULL,
    constraint match_games_map_id_fkey FOREIGN KEY (map_id) REFERENCES maps(id),
    constraint match_games_reported_by_fkey FOREIGN KEY (reported_by) REFERENCES users(id) ON DELETE SET NULL,
    constraint match_games_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint match_games_tournament_id_side_a_fkey FOREIGN KEY (tournament_id, side_a) REFERENCES teams(tournament_id, id),
    constraint match_games_tournament_id_side_b_fkey FOREIGN KEY (tournament_id, side_b) REFERENCES teams(tournament_id, id),
    constraint match_games_tournament_id_stage_fkey FOREIGN KEY (tournament_id, stage) REFERENCES tournament_stages(tournament_id, "position"),
    constraint match_games_a_frags_check CHECK (a_frags >= '-999'::integer AND a_frags <= 999),
    constraint match_games_b_frags_check CHECK (b_frags >= '-999'::integer AND b_frags <= 999),
    constraint match_games_confirmed CHECK ((status = 'confirmed'::text) = (confirmed_via IS NOT NULL)),
    constraint match_games_confirmed_at CHECK ((status = 'confirmed'::text) = (confirmed_at IS NOT NULL)),
    constraint match_games_confirmed_via_check CHECK (confirmed_via = ANY (ARRAY['opponent'::text, 'deadline'::text, 'organizer'::text])),
    constraint match_games_contest_a_frags_check CHECK (contest_a_frags >= '-999'::integer AND contest_a_frags <= 999),
    constraint match_games_contest_b_frags_check CHECK (contest_b_frags >= '-999'::integer AND contest_b_frags <= 999),
    constraint match_games_contest_comment CHECK ((contested_at IS NULL) = (contest_comment IS NULL)),
    constraint match_games_contest_comment_check CHECK (length(contest_comment) >= 1 AND length(contest_comment) <= 280),
    constraint match_games_contest_notify CHECK (contest_notify_at IS NULL OR status = 'contested'::text),
    constraint match_games_contest_proposal CHECK ((contest_map_id IS NULL) = (contest_a_frags IS NULL) AND (contest_a_frags IS NULL) = (contest_b_frags IS NULL)),
    constraint match_games_contest_proposal_status CHECK (contest_map_id IS NULL OR status = 'contested'::text),
    constraint match_games_contest_proposal_tied CHECK (contest_a_frags IS NULL OR contest_a_frags <> contest_b_frags),
    constraint match_games_contested CHECK ((status = 'contested'::text) = (contested_at IS NOT NULL)),
    constraint match_games_contested_by CHECK (contested_by IS NULL OR contested_at IS NOT NULL),
    constraint match_games_deadline CHECK (confirmed_via <> 'deadline'::text OR confirmed_by IS NULL AND confirmed_at = confirm_by),
    constraint match_games_entered CHECK (reported_side IS NOT NULL OR confirmed_via = 'organizer'::text),
    constraint match_games_frags CHECK ((a_frags IS NULL) = (b_frags IS NULL)),
    constraint match_games_frags_map CHECK (a_frags IS NULL OR map_id IS NOT NULL),
    constraint match_games_frags_winner CHECK (a_frags IS NULL OR a_frags <> b_frags AND (winner = side_a) = (a_frags > b_frags)),
    constraint match_games_match_key_check CHECK (match_key ~ '^(wb|lb|gf|rr|sw|pl)-[1-9][0-9]*-[1-9][0-9]*$'::text),
    constraint match_games_number_check CHECK (number >= 1 AND number <= 255),
    constraint match_games_opponent CHECK (confirmed_via <> 'opponent'::text OR reported_side IS NOT NULL),
    constraint match_games_reported CHECK ((reported_side IS NULL) = (confirm_by IS NULL)),
    constraint match_games_reported_side_check CHECK (reported_side = ANY (ARRAY['a'::text, 'b'::text])),
    constraint match_games_sides CHECK (side_a <> side_b),
    constraint match_games_status_check CHECK (status = ANY (ARRAY['pending'::text, 'contested'::text, 'confirmed'::text])),
    constraint match_games_window CHECK (confirm_by IS NULL OR confirm_by > reported_at),
    constraint match_games_winner CHECK (winner = side_a OR winner = side_b)
);

CREATE INDEX match_games_contest_notify_at ON match_games USING btree (contest_notify_at) WHERE (contest_notify_at IS NOT NULL);
CREATE INDEX match_games_due_idx ON match_games USING btree (tournament_id, confirm_by) WHERE (status = 'pending'::text);

CREATE TRIGGER match_games_lineup AFTER INSERT OR UPDATE OF side_a, side_b ON match_games FOR EACH ROW EXECUTE FUNCTION match_games_lineup();
CREATE CONSTRAINT TRIGGER match_games_lineup_required AFTER INSERT OR UPDATE ON match_games DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION match_games_lineup_required();
CREATE TRIGGER match_games_rating_dirty AFTER INSERT OR DELETE OR UPDATE ON match_games FOR EACH ROW EXECUTE FUNCTION match_games_rating_dirty();
CREATE TRIGGER match_games_screenshots AFTER DELETE ON match_games FOR EACH ROW EXECUTE FUNCTION match_games_screenshots();
CREATE CONSTRAINT TRIGGER match_games_series AFTER INSERT OR DELETE OR UPDATE ON match_games DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION match_series_changed();

-- A escalação do mapa: quem está no time e na comunidade (ninguém nela: todos); no time sem jogadores, a do último mapa que ele jogou (sem nenhum, recusa).
CREATE OR REPLACE FUNCTION match_games_lineup()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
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
end $function$;

CREATE OR REPLACE FUNCTION match_games_rating_dirty()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if tg_op <> 'INSERT' and old.status = 'confirmed' then
        perform rating_mark_dirty(old.tenant_id);
    elsif tg_op <> 'DELETE' and new.status = 'confirmed' then
        perform rating_mark_dirty(new.tenant_id);
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION match_games_screenshots()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    delete from match_screenshots
    where tournament_id = old.tournament_id and stage = old.stage
      and match_key = old.match_key and number = old.number;
    return null;
end $function$;
