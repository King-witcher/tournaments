-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table veto_room_seats (
    id bigint generated always as identity not null,
    room_id bigint not null,
    side text not null,
    position smallint not null,
    token text,
    name text,
    constraint veto_room_seats_pkey PRIMARY KEY (id),
    constraint veto_room_seats_room_id_id_key UNIQUE (room_id, id),
    constraint veto_room_seats_room_id_side_position_key UNIQUE (room_id, side, "position"),
    constraint veto_room_seats_token_key UNIQUE (token),
    constraint veto_room_seats_room_id_fkey FOREIGN KEY (room_id) REFERENCES veto_rooms(id) ON DELETE CASCADE,
    constraint veto_room_seats_name CHECK (char_length(name) >= 1 AND char_length(name) <= 32 AND name = btrim(name)),
    constraint veto_room_seats_position CHECK ("position" >= 1 AND "position" <= 4),
    constraint veto_room_seats_side CHECK (side = ANY (ARRAY['a'::text, 'b'::text])),
    constraint veto_room_seats_token CHECK (token ~ '^[1-9A-HJ-NP-Za-km-z]{22}$'::text)
);

CREATE CONSTRAINT TRIGGER veto_room_seats_coherent AFTER INSERT OR DELETE ON veto_room_seats DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION veto_rooms_coherent();
CREATE TRIGGER veto_room_seats_frozen BEFORE UPDATE ON veto_room_seats FOR EACH ROW EXECUTE FUNCTION veto_room_seats_frozen();

CREATE OR REPLACE FUNCTION veto_room_seats_frozen()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if (new.id, new.room_id, new.side, new.position, new.token)
       is distinct from (old.id, old.room_id, old.side, old.position, old.token)
       or (old.name is not null and new.name is distinct from old.name) then
        raise exception 'lugar % da sala de veto não muda', old.id
            using errcode = 'check_violation', constraint = 'veto_room_seats_frozen';
    end if;
    return new;
end $function$;
