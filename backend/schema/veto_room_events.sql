-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table veto_room_events (
    id bigint generated always as identity not null,
    room_id bigint not null,
    kind text not null,
    game smallint,
    side text,
    map_id bigint,
    champion_id bigint,
    seed bigint,
    timeout boolean default false not null,
    actor bigint,
    player_id bigint,
    pick_game smallint,
    gave_way boolean default false not null,
    created_at timestamp with time zone default now() not null,
    constraint veto_room_events_pkey PRIMARY KEY (id),
    constraint veto_room_events_champion_id_fkey FOREIGN KEY (champion_id) REFERENCES champions(id),
    constraint veto_room_events_room_id_actor_fkey FOREIGN KEY (room_id, actor) REFERENCES veto_room_seats(room_id, id),
    constraint veto_room_events_room_id_fkey FOREIGN KEY (room_id) REFERENCES veto_rooms(id) ON DELETE CASCADE,
    constraint veto_room_events_room_id_map_id_fkey FOREIGN KEY (room_id, map_id) REFERENCES veto_room_maps(room_id, map_id),
    constraint veto_room_events_room_id_player_id_fkey FOREIGN KEY (room_id, player_id) REFERENCES veto_room_seats(room_id, id),
    constraint veto_room_events_gave_way CHECK (NOT gave_way OR player_id IS NOT NULL),
    constraint veto_room_events_kind CHECK (kind = ANY (ARRAY['ready'::text, 'unready'::text, 'begin'::text, 'ban'::text, 'pick'::text])),
    -- Só o pick de campeão tem partida, de 1 a 32 (o teto do melhor de N da sala).
    constraint veto_room_events_pick_game CHECK ((pick_game IS NOT NULL) = (kind = 'pick'::text AND champion_id IS NOT NULL) AND (pick_game IS NULL OR pick_game >= 1 AND pick_game <= 32)),
    constraint veto_room_events_player CHECK (player_id IS NULL OR kind = 'pick'::text AND champion_id IS NOT NULL),
    constraint veto_room_events_shape CHECK (
    CASE kind
        WHEN 'ready'::text THEN game IS NULL AND side IS NOT NULL AND actor IS NOT NULL AND map_id IS NULL AND champion_id IS NULL
        WHEN 'unready'::text THEN game IS NULL AND side IS NOT NULL AND actor IS NOT NULL AND map_id IS NULL AND champion_id IS NULL
        WHEN 'begin'::text THEN game = 1 AND side IS NOT NULL AND seed IS NOT NULL AND map_id IS NULL AND champion_id IS NULL
        ELSE game = 1 AND side IS NOT NULL AND (map_id IS NULL) <> (champion_id IS NULL)
    END),
    constraint veto_room_events_side CHECK (side = ANY (ARRAY['a'::text, 'b'::text])),
    constraint veto_room_events_timeout CHECK (NOT timeout OR (kind = ANY (ARRAY['ban'::text, 'pick'::text])) AND actor IS NULL)
);

CREATE UNIQUE INDEX veto_room_events_begin_once ON veto_room_events USING btree (room_id) WHERE (kind = 'begin'::text);
CREATE INDEX veto_room_events_room_idx ON veto_room_events USING btree (room_id, id);

CREATE TRIGGER veto_room_events_guard BEFORE INSERT OR UPDATE ON veto_room_events FOR EACH ROW EXECUTE FUNCTION veto_room_events_guard();

CREATE OR REPLACE FUNCTION veto_room_events_guard()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
declare
    begun boolean;
    marked boolean;
begin
    if tg_op = 'UPDATE' then
        raise exception 'evento % da sala de veto não muda', old.id
            using errcode = 'check_violation', constraint = 'veto_room_events_immutable';
    end if;
    begun := exists (select 1 from veto_room_events
                     where room_id = new.room_id and kind = 'begin');
    if (new.kind in ('ready', 'unready') and begun)
       or (new.kind not in ('ready', 'unready', 'begin') and not begun) then
        raise exception 'evento % fora de ordem na sala de veto %', new.kind, new.room_id
            using errcode = 'check_violation', constraint = 'veto_room_events_order';
    end if;
    if new.kind in ('ready', 'unready') then
        marked := coalesce((select e.kind = 'ready' from veto_room_events e
                            where e.room_id = new.room_id and e.actor = new.actor
                              and e.kind in ('ready', 'unready')
                            order by e.id desc
                            limit 1), false);
        if marked = (new.kind = 'ready') then
            raise exception '% repetido do lugar % na sala de veto %', new.kind, new.actor,
                    new.room_id
                using errcode = 'check_violation', constraint = 'veto_room_events_ready_toggle';
        end if;
    end if;
    return new;
end $function$;
