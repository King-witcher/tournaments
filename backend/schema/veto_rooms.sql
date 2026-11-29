-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table veto_rooms (
    id bigint generated always as identity not null,
    manage_token text not null,
    spectator_token text not null,
    created_by bigint,
    team_size smallint not null,
    best_of smallint not null,
    map_mode text not null,
    veto_order text not null,
    champion_phase boolean not null,
    bans_per_series smallint not null,
    mirror boolean not null,
    same_team boolean not null,
    no_repeat text,
    step_seconds integer not null,
    team_pick_seconds integer not null,
    created_at timestamp with time zone default now() not null,
    expires_at timestamp with time zone not null,
    due_at timestamp with time zone,
    pick_order text default 'alternating'::text not null,
    who_starts text default 'draw'::text not null,
    -- Quem age pelo time: captain = só o lugar 1 de cada lado tem link e faz tudo; all = um link por lugar.
    team_actors text default 'all'::text not null,
    constraint veto_rooms_pkey PRIMARY KEY (id),
    constraint veto_rooms_manage_token_key UNIQUE (manage_token),
    constraint veto_rooms_spectator_token_key UNIQUE (spectator_token),
    constraint veto_rooms_created_by_fkey FOREIGN KEY (created_by) REFERENCES users(id) ON DELETE SET NULL,
    constraint veto_rooms_bans CHECK (bans_per_series >= 0 AND bans_per_series <= 3),
    -- Melhor de N da sala: de 1 a 32, pares inclusive.
    constraint veto_rooms_best_of CHECK (best_of >= 1 AND best_of <= 32),
    constraint veto_rooms_blind_needs_mirror CHECK (pick_order <> 'blind'::text OR mirror),
    constraint veto_rooms_has_a_phase CHECK (map_mode <> 'off'::text OR champion_phase),
    constraint veto_rooms_manage_token CHECK (manage_token ~ '^[1-9A-HJ-NP-Za-km-z]{22}$'::text),
    constraint veto_rooms_map_mode CHECK (map_mode = ANY (ARRAY['veto'::text, 'off'::text])),
    constraint veto_rooms_no_repeat CHECK (no_repeat = ANY (ARRAY['player'::text, 'team'::text])),
    constraint veto_rooms_pick_order CHECK (pick_order = ANY (ARRAY['alternating'::text, 'blind'::text, 'open'::text])),
    constraint veto_rooms_spectator_token CHECK (spectator_token ~ '^[1-9A-HJ-NP-Za-km-z]{22}$'::text),
    constraint veto_rooms_step_seconds CHECK (step_seconds >= 10 AND step_seconds <= 300),
    constraint veto_rooms_team_actors CHECK (team_actors = ANY (ARRAY['captain'::text, 'all'::text])),
    constraint veto_rooms_team_pick_seconds CHECK (team_pick_seconds >= 15 AND team_pick_seconds <= 300),
    constraint veto_rooms_team_size CHECK (team_size >= 1 AND team_size <= 4),
    constraint veto_rooms_veto_order CHECK (veto_order = ANY (ARRAY['bans_first'::text, 'alternating'::text])),
    constraint veto_rooms_who_starts CHECK (who_starts = ANY (ARRAY['draw'::text, 'a'::text]))
);

CREATE INDEX veto_rooms_anonymous_idx ON veto_rooms USING btree (expires_at) WHERE (created_by IS NULL);
CREATE INDEX veto_rooms_due_idx ON veto_rooms USING btree (due_at) WHERE (due_at IS NOT NULL);
CREATE INDEX veto_rooms_expires_idx ON veto_rooms USING btree (expires_at);

CREATE CONSTRAINT TRIGGER veto_rooms_coherent AFTER INSERT ON veto_rooms DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION veto_rooms_coherent();
CREATE TRIGGER veto_rooms_frozen BEFORE UPDATE ON veto_rooms FOR EACH ROW EXECUTE FUNCTION veto_rooms_frozen();

CREATE OR REPLACE FUNCTION veto_rooms_frozen()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if (new.id, new.manage_token, new.spectator_token, new.team_size, new.best_of, new.map_mode,
        new.veto_order, new.champion_phase, new.bans_per_series, new.mirror, new.same_team,
        new.no_repeat, new.step_seconds, new.team_pick_seconds, new.created_at, new.pick_order,
        new.who_starts, new.team_actors)
       is distinct from
       (old.id, old.manage_token, old.spectator_token, old.team_size, old.best_of, old.map_mode,
        old.veto_order, old.champion_phase, old.bans_per_series, old.mirror, old.same_team,
        old.no_repeat, old.step_seconds, old.team_pick_seconds, old.created_at, old.pick_order,
        old.who_starts, old.team_actors) then
        raise exception 'configuração da sala de veto % não muda', old.id
            using errcode = 'check_violation', constraint = 'veto_rooms_frozen';
    end if;
    return new;
end $function$;
