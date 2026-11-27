-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table match_veto_events (
    id bigint generated always as identity not null,
    tenant_id bigint not null,
    tournament_id bigint not null,
    stage smallint not null,
    match_key text not null,
    side_a bigint not null,
    side_b bigint not null,
    -- ready/unready: um jogador marca ou desfaz o "Pronto" (antes do veto, alternando). begin: o veto começa. game: a partida seguinte começa. ban, pick, vote: um passo. undo: desfaz o último passo. undo_request e undo_declined: o pedido de desfazer e a recusa.
    kind text not null,
    game smallint,
    side text,
    map_id bigint,
    played_map_id bigint,
    champion_id bigint,
    seed bigint,
    timeout boolean default false not null,
    actor bigint,
    created_at timestamp with time zone default now() not null,
    player_id bigint,
    pick_game smallint,
    gave_way boolean default false not null,
    constraint match_veto_events_pkey PRIMARY KEY (id),
    constraint match_veto_events_actor_fkey FOREIGN KEY (actor) REFERENCES users(id) ON DELETE SET NULL,
    constraint match_veto_events_champion_id_fkey FOREIGN KEY (champion_id) REFERENCES champions(id),
    constraint match_veto_events_played_map_id_fkey FOREIGN KEY (played_map_id) REFERENCES maps(id),
    constraint match_veto_events_player_fkey FOREIGN KEY (tournament_id, player_id) REFERENCES participants(tournament_id, user_id),
    constraint match_veto_events_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint match_veto_events_tournament_id_map_id_fkey FOREIGN KEY (tournament_id, map_id) REFERENCES tournament_maps(tournament_id, map_id),
    constraint match_veto_events_tournament_id_side_a_fkey FOREIGN KEY (tournament_id, side_a) REFERENCES teams(tournament_id, id),
    constraint match_veto_events_tournament_id_side_b_fkey FOREIGN KEY (tournament_id, side_b) REFERENCES teams(tournament_id, id),
    constraint match_veto_events_tournament_id_stage_fkey FOREIGN KEY (tournament_id, stage) REFERENCES tournament_stages(tournament_id, "position"),
    constraint match_veto_events_game CHECK (game >= 1 AND game <= 255),
    constraint match_veto_events_gave_way CHECK (NOT gave_way OR player_id IS NOT NULL),
    constraint match_veto_events_kind CHECK (kind = ANY (ARRAY['ready'::text, 'unready'::text, 'begin'::text, 'game'::text, 'ban'::text, 'pick'::text, 'vote'::text, 'undo'::text, 'undo_request'::text, 'undo_declined'::text])),
    constraint match_veto_events_match_key CHECK (match_key ~ '^(wb|lb|gf|rr|sw|pl)-[1-9][0-9]*-[1-9][0-9]*$'::text),
    constraint match_veto_events_pick_game CHECK ((pick_game IS NOT NULL) = (kind = 'pick'::text AND champion_id IS NOT NULL) AND (pick_game IS NULL OR pick_game >= game AND pick_game <= 255)),
    constraint match_veto_events_played_map CHECK (played_map_id IS NULL OR kind = 'game'::text),
    constraint match_veto_events_player CHECK (player_id IS NULL OR kind = 'pick'::text AND champion_id IS NOT NULL),
    constraint match_veto_events_seed CHECK ((seed IS NOT NULL) = (kind = 'begin'::text)),
    constraint match_veto_events_shape CHECK (
    CASE kind
        WHEN 'ready'::text THEN game IS NULL AND side IS NOT NULL AND map_id IS NULL AND champion_id IS NULL
        WHEN 'unready'::text THEN game IS NULL AND side IS NOT NULL AND map_id IS NULL AND champion_id IS NULL
        WHEN 'begin'::text THEN game = 1 AND side IS NOT NULL AND seed IS NOT NULL AND map_id IS NULL AND champion_id IS NULL
        WHEN 'game'::text THEN game >= 2 AND side IS NULL AND map_id IS NULL AND champion_id IS NULL
        WHEN 'vote'::text THEN game IS NOT NULL AND side IS NOT NULL AND map_id IS NOT NULL AND champion_id IS NULL
        WHEN 'ban'::text THEN game IS NOT NULL AND side IS NOT NULL AND (map_id IS NULL) <> (champion_id IS NULL)
        WHEN 'pick'::text THEN game IS NOT NULL AND side IS NOT NULL AND (map_id IS NULL) <> (champion_id IS NULL)
        WHEN 'undo'::text THEN game IS NOT NULL AND side IS NULL AND map_id IS NULL AND champion_id IS NULL
        ELSE game IS NOT NULL AND side IS NOT NULL AND map_id IS NULL AND champion_id IS NULL
    END),
    constraint match_veto_events_side CHECK (side = ANY (ARRAY['a'::text, 'b'::text])),
    constraint match_veto_events_sides CHECK (side_a <> side_b),
    constraint match_veto_events_timeout CHECK (NOT timeout OR (kind = ANY (ARRAY['ban'::text, 'pick'::text, 'vote'::text])) AND actor IS NULL)
);

CREATE UNIQUE INDEX match_veto_events_begin_once ON match_veto_events USING btree (tournament_id, stage, match_key) WHERE (kind = 'begin'::text);
CREATE UNIQUE INDEX match_veto_events_game_once ON match_veto_events USING btree (tournament_id, stage, match_key, game) WHERE (kind = ANY (ARRAY['begin'::text, 'game'::text]));
CREATE INDEX match_veto_events_match_idx ON match_veto_events USING btree (tournament_id, stage, match_key, id);
CREATE INDEX match_veto_events_player_idx ON match_veto_events USING btree (tournament_id, player_id) WHERE (player_id IS NOT NULL);

CREATE TRIGGER match_veto_events_guard BEFORE INSERT OR UPDATE ON match_veto_events FOR EACH ROW EXECUTE FUNCTION match_veto_events_guard();

CREATE OR REPLACE FUNCTION match_veto_events_guard()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
declare
    begun boolean;
    marked boolean;
begin
    if tg_op = 'UPDATE' then
        if old.actor is not null and new.actor is null
           and to_jsonb(new) - 'actor' = to_jsonb(old) - 'actor' then
            return new;
        end if;
        raise exception 'evento de veto % não muda', old.id
            using errcode = 'check_violation', constraint = 'match_veto_events_immutable';
    end if;
    if exists (select 1 from match_veto_events
               where tournament_id = new.tournament_id and stage = new.stage
                 and match_key = new.match_key
                 and (side_a, side_b) <> (new.side_a, new.side_b)) then
        raise exception 'veto da partida % com outros lados', new.match_key
            using errcode = 'check_violation', constraint = 'match_veto_events_same_sides';
    end if;
    begun := exists (select 1 from match_veto_events
                     where tournament_id = new.tournament_id and stage = new.stage
                       and match_key = new.match_key and kind = 'begin');
    if (new.kind in ('ready', 'unready') and begun)
       or (new.kind not in ('ready', 'unready', 'begin') and not begun) then
        raise exception 'evento % fora de ordem no veto da partida %', new.kind, new.match_key
            using errcode = 'check_violation', constraint = 'match_veto_events_order';
    end if;
    if new.kind in ('ready', 'unready') then
        marked := coalesce((select e.kind = 'ready' from match_veto_events e
                            where e.tournament_id = new.tournament_id and e.stage = new.stage
                              and e.match_key = new.match_key and e.side = new.side
                              and e.actor = new.actor and e.kind in ('ready', 'unready')
                            order by e.id desc
                            limit 1), false);
        if marked = (new.kind = 'ready') then
            raise exception '% repetido de % no veto da partida %', new.kind, new.actor,
                    new.match_key
                using errcode = 'check_violation', constraint = 'match_veto_events_ready_toggle';
        end if;
    end if;
    if new.player_id is not null
       and not exists (select 1 from participants p
                       where p.tournament_id = new.tournament_id and p.user_id = new.player_id
                         and p.team_id = case new.side when 'a' then new.side_a
                                                       else new.side_b end)
    then
        raise exception 'jogador % fora do time do lado % no veto de %', new.player_id,
                new.side, new.match_key
            using errcode = 'check_violation', constraint = 'match_veto_events_player_team';
    end if;
    return new;
end $function$;
