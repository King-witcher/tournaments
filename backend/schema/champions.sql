-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table champions (
    id bigint generated always as identity not null,
    slug text not null,
    name text not null,
    active boolean default true not null,
    constraint champions_pkey PRIMARY KEY (id),
    constraint champions_name_key UNIQUE (name),
    constraint champions_slug_key UNIQUE (slug),
    constraint champions_name_check CHECK (length(name) >= 1 AND length(name) <= 64),
    constraint champions_slug_check CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'::text)
);
