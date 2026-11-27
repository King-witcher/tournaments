-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table rating_history (
    tenant_id bigint not null,
    user_id bigint not null,
    seq integer not null,
    game_id bigint,
    adjustment_id bigint,
    won boolean,
    delta integer not null,
    rating_after integer not null,
    at timestamp with time zone not null,
    constraint rating_history_pkey PRIMARY KEY (tenant_id, user_id, seq),
    constraint rating_history_tenant_id_user_id_fkey FOREIGN KEY (tenant_id, user_id) REFERENCES tenant_members(tenant_id, user_id) ON DELETE CASCADE,
    constraint rating_history_event CHECK (num_nonnulls(game_id, adjustment_id) = 1),
    constraint rating_history_game CHECK ((game_id IS NULL) = (won IS NULL)),
    constraint rating_history_seq_check CHECK (seq >= 1)
);
