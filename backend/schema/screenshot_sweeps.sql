-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table screenshot_sweeps (
    singleton boolean default true not null,
    swept_at timestamp with time zone not null,
    constraint screenshot_sweeps_pkey PRIMARY KEY (singleton),
    constraint screenshot_sweeps_singleton_check CHECK (singleton)
);
