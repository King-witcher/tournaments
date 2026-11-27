-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table ticket_numbers (
    tenant_id bigint not null,
    tournament_id bigint not null,
    last_number integer not null,
    constraint ticket_numbers_pkey PRIMARY KEY (tournament_id),
    constraint ticket_numbers_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint ticket_numbers_last_number_check CHECK (last_number >= 1)
);
