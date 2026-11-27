-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table image_sweeps (
    singleton boolean default true not null,
    swept_at timestamp with time zone not null,
    constraint image_sweeps_pkey PRIMARY KEY (singleton),
    constraint image_sweeps_singleton_check CHECK (singleton)
);
