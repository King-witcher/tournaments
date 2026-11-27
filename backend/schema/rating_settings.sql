-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table rating_settings (
    tenant_id bigint not null,
    initial integer not null,
    k_min integer not null,
    k_max integer not null,
    k_decay integer not null,
    updated_by bigint,
    updated_at timestamp with time zone default now() not null,
    constraint rating_settings_pkey PRIMARY KEY (tenant_id),
    constraint rating_settings_tenant_id_fkey FOREIGN KEY (tenant_id) REFERENCES tenants(id) ON DELETE CASCADE,
    constraint rating_settings_tenant_id_updated_by_fkey FOREIGN KEY (tenant_id, updated_by) REFERENCES tenant_members(tenant_id, user_id) ON DELETE SET NULL (updated_by),
    constraint rating_settings_initial_check CHECK (initial >= 100 AND initial <= 3000),
    constraint rating_settings_k_decay_check CHECK (k_decay >= 1 AND k_decay <= 100),
    constraint rating_settings_k_max_check CHECK (k_max >= 1 AND k_max <= 200),
    constraint rating_settings_k_min_check CHECK (k_min >= 1 AND k_min <= 100),
    constraint rating_settings_k_order CHECK (k_min <= k_max)
);

CREATE TRIGGER rating_settings_dirty AFTER INSERT OR DELETE OR UPDATE ON rating_settings FOR EACH ROW EXECUTE FUNCTION rating_source_dirty();
