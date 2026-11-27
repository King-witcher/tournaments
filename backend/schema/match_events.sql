-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table match_events (
    id bigint generated always as identity not null,
    tenant_id bigint not null,
    tournament_id bigint not null,
    stage smallint not null,
    match_key text not null,
    kind text not null,
    actor bigint,
    winner bigint,
    winner_maps smallint,
    loser_maps smallint,
    comment text,
    created_at timestamp with time zone default now() not null,
    game smallint,
    constraint match_events_pkey PRIMARY KEY (id),
    constraint match_events_actor_fkey FOREIGN KEY (actor) REFERENCES users(id) ON DELETE SET NULL,
    constraint match_events_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint match_events_tournament_id_stage_fkey FOREIGN KEY (tournament_id, stage) REFERENCES tournament_stages(tournament_id, "position"),
    constraint match_events_tournament_id_winner_fkey FOREIGN KEY (tournament_id, winner) REFERENCES teams(tournament_id, id),
    constraint match_events_auto_walkover_actor CHECK (kind <> 'auto_walkover'::text OR actor IS NULL),
    constraint match_events_check CHECK ((winner_maps IS NULL) = (loser_maps IS NULL)),
    constraint match_events_check3 CHECK (kind <> 'contested'::text OR comment IS NOT NULL),
    constraint match_events_check4 CHECK (kind <> 'auto_confirmed'::text OR actor IS NULL),
    constraint match_events_comment_check CHECK (length(comment) >= 1 AND length(comment) <= 280),
    constraint match_events_decided_actor CHECK (kind <> 'decided'::text OR actor IS NULL),
    constraint match_events_game_check CHECK (game >= 1 AND game <= 255),
    constraint match_events_kind_check CHECK (kind = ANY (ARRAY['reported'::text, 'confirmed'::text, 'auto_confirmed'::text, 'contested'::text, 'resolved'::text, 'entered'::text, 'corrected'::text, 'walkover'::text, 'auto_walkover'::text, 'voided'::text, 'replay'::text, 'decided'::text, 'reopened'::text])),
    constraint match_events_maps_check CHECK (winner_maps IS NULL OR winner IS NOT NULL AND loser_maps >= 0 AND winner_maps > loser_maps OR kind = 'decided'::text AND winner IS NULL AND match_key ~ '^rr-'::text AND winner_maps = loser_maps AND winner_maps >= 1),
    constraint match_events_match_key_check CHECK (match_key ~ '^(wb|lb|gf|rr|sw|pl)-[1-9][0-9]*-[1-9][0-9]*$'::text),
    constraint match_events_outcome_check CHECK (
    CASE
        WHEN game IS NOT NULL THEN (kind = ANY (ARRAY['reported'::text, 'confirmed'::text, 'auto_confirmed'::text, 'contested'::text, 'resolved'::text, 'entered'::text, 'corrected'::text, 'voided'::text, 'replay'::text])) AND winner_maps IS NULL AND (winner IS NOT NULL) = (kind = ANY (ARRAY['reported'::text, 'resolved'::text, 'entered'::text, 'corrected'::text]))
        WHEN kind = 'replay'::text THEN false
        WHEN kind = 'decided'::text THEN winner_maps IS NOT NULL
        WHEN kind = ANY (ARRAY['reported'::text, 'resolved'::text, 'entered'::text, 'corrected'::text]) THEN winner IS NOT NULL AND winner_maps IS NOT NULL
        WHEN kind = ANY (ARRAY['walkover'::text, 'auto_walkover'::text]) THEN winner IS NOT NULL AND winner_maps IS NULL
        ELSE winner IS NULL AND winner_maps IS NULL
    END)
);

CREATE INDEX match_events_match_idx ON match_events USING btree (tournament_id, stage, match_key, created_at);
