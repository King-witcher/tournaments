-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table match_game_players (
    tenant_id bigint not null,
    tournament_id bigint not null,
    game_id bigint not null,
    side text not null,
    user_id bigint not null,
    constraint match_game_players_pkey PRIMARY KEY (game_id, user_id),
    -- Alvo da chave estrangeira de match_game_champions: o jogador com o lado dele no mapa.
    constraint match_game_players_side_key UNIQUE (game_id, user_id, side),
    constraint match_game_players_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint match_game_players_tournament_id_game_id_fkey FOREIGN KEY (tournament_id, game_id) REFERENCES match_games(tournament_id, id) ON DELETE CASCADE,
    constraint match_game_players_tournament_id_user_id_fkey FOREIGN KEY (tournament_id, user_id) REFERENCES participants(tournament_id, user_id),
    constraint match_game_players_side_check CHECK (side = ANY (ARRAY['a'::text, 'b'::text]))
);

CREATE INDEX match_game_players_user_idx ON match_game_players USING btree (tournament_id, user_id);

CREATE TRIGGER match_game_players_guard BEFORE INSERT OR UPDATE ON match_game_players FOR EACH ROW EXECUTE FUNCTION match_game_players_guard();
CREATE TRIGGER match_game_players_rating_dirty AFTER INSERT OR DELETE ON match_game_players FOR EACH ROW EXECUTE FUNCTION match_game_players_rating_dirty();
CREATE CONSTRAINT TRIGGER match_game_players_required AFTER DELETE ON match_game_players DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION match_games_lineup_required();

-- A escalação não muda, e quem entra é do time do lado (no time sem jogadores, jogou por ele antes).
CREATE OR REPLACE FUNCTION match_game_players_guard()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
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
end $function$;

CREATE OR REPLACE FUNCTION match_game_players_rating_dirty()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if tg_op = 'DELETE' then
        if exists (select 1 from match_games where id = old.game_id and status = 'confirmed') then
            perform rating_mark_dirty(old.tenant_id);
        end if;
    elsif exists (select 1 from match_games where id = new.game_id and status = 'confirmed') then
        perform rating_mark_dirty(new.tenant_id);
    end if;
    return null;
end $function$;
