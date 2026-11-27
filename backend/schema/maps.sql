-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table maps (
    id bigint generated always as identity not null,
    slug text not null,
    name text not null,
    duel_pool boolean default false not null,
    active boolean default true not null,
    default_position smallint,
    constraint maps_pkey PRIMARY KEY (id),
    constraint maps_default_position_key UNIQUE (default_position),
    constraint maps_name_key UNIQUE (name),
    constraint maps_slug_key UNIQUE (slug),
    constraint maps_default_in_duel_pool CHECK (default_position IS NULL OR duel_pool),
    constraint maps_default_position_check CHECK (default_position >= 1 AND default_position <= 32),
    constraint maps_name_check CHECK (length(name) >= 1 AND length(name) <= 64),
    constraint maps_slug_check CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'::text)
);
