-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table feedback_sweeps (
    singleton boolean default true not null,
    swept_at timestamp with time zone not null,
    constraint feedback_sweeps_pkey PRIMARY KEY (singleton),
    constraint feedback_sweeps_singleton_check CHECK (singleton)
);
