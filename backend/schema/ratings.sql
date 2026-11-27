-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table ratings (
    tenant_id bigint not null,
    user_id bigint not null,
    rating integer not null,
    games integer not null,
    wins integer not null,
    losses integer not null,
    last_game_at timestamp with time zone,
    constraint ratings_pkey PRIMARY KEY (tenant_id, user_id),
    constraint ratings_tenant_id_user_id_fkey FOREIGN KEY (tenant_id, user_id) REFERENCES tenant_members(tenant_id, user_id) ON DELETE CASCADE,
    constraint ratings_games_check CHECK (games >= 0),
    constraint ratings_last_game CHECK ((games = 0) = (last_game_at IS NULL)),
    constraint ratings_losses_check CHECK (losses >= 0),
    constraint ratings_record CHECK ((wins + losses) = games),
    constraint ratings_wins_check CHECK (wins >= 0)
);
