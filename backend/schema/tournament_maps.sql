-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table tournament_maps (
    tournament_id bigint not null,
    map_id bigint not null,
    position smallint not null,
    constraint tournament_maps_pkey PRIMARY KEY (tournament_id, map_id),
    constraint tournament_maps_tournament_id_position_key UNIQUE (tournament_id, "position"),
    constraint tournament_maps_map_id_fkey FOREIGN KEY (map_id) REFERENCES maps(id),
    constraint tournament_maps_tournament_id_fkey FOREIGN KEY (tournament_id) REFERENCES tournaments(id) ON DELETE CASCADE,
    constraint tournament_maps_position CHECK ("position" >= 1 AND "position" <= 64)
);

CREATE TRIGGER tournament_maps_frozen_after_start BEFORE INSERT OR DELETE OR UPDATE ON tournament_maps FOR EACH ROW EXECUTE FUNCTION tournament_maps_frozen_after_start();
CREATE CONSTRAINT TRIGGER tournament_maps_pool AFTER INSERT OR DELETE OR UPDATE ON tournament_maps DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION tournament_map_pool_changed();

CREATE OR REPLACE FUNCTION tournament_maps_frozen_after_start()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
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
end $function$;
