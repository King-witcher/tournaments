-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table audit_sweeps (
    singleton boolean default true not null,
    swept_at timestamp with time zone not null,
    constraint audit_sweeps_pkey PRIMARY KEY (singleton),
    constraint audit_sweeps_singleton_check CHECK (singleton)
);
