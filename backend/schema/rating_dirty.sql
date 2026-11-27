-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table rating_dirty (
    id bigint generated always as identity not null,
    tenant_id bigint not null,
    created_at timestamp with time zone default now() not null,
    constraint rating_dirty_pkey PRIMARY KEY (id),
    constraint rating_dirty_tenant_id_fkey FOREIGN KEY (tenant_id) REFERENCES tenants(id) ON DELETE CASCADE
);

CREATE INDEX rating_dirty_tenant_idx ON rating_dirty USING btree (tenant_id);
