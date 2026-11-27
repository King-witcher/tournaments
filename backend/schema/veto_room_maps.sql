-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table veto_room_maps (
    room_id bigint not null,
    map_id bigint not null,
    position smallint not null,
    constraint veto_room_maps_pkey PRIMARY KEY (room_id, map_id),
    constraint veto_room_maps_room_id_position_key UNIQUE (room_id, "position"),
    constraint veto_room_maps_map_id_fkey FOREIGN KEY (map_id) REFERENCES maps(id),
    constraint veto_room_maps_room_id_fkey FOREIGN KEY (room_id) REFERENCES veto_rooms(id) ON DELETE CASCADE,
    constraint veto_room_maps_position CHECK ("position" >= 1 AND "position" <= 32)
);

CREATE CONSTRAINT TRIGGER veto_room_maps_coherent AFTER INSERT OR DELETE ON veto_room_maps DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION veto_rooms_coherent();
