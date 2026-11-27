-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table rating_adjustments (
    id bigint generated always as identity not null,
    tenant_id bigint not null,
    user_id bigint not null,
    delta integer not null,
    reason text not null,
    created_by bigint,
    created_at timestamp with time zone default now() not null,
    constraint rating_adjustments_pkey PRIMARY KEY (id),
    constraint rating_adjustments_tenant_id_created_by_fkey FOREIGN KEY (tenant_id, created_by) REFERENCES tenant_members(tenant_id, user_id) ON DELETE SET NULL (created_by),
    constraint rating_adjustments_tenant_id_user_id_fkey FOREIGN KEY (tenant_id, user_id) REFERENCES tenant_members(tenant_id, user_id) ON DELETE CASCADE,
    constraint rating_adjustments_delta_check CHECK (delta <> 0 AND delta >= '-1000'::integer AND delta <= 1000),
    constraint rating_adjustments_reason_check CHECK (length(reason) >= 1 AND length(reason) <= 280)
);

CREATE INDEX rating_adjustments_created_by_idx ON rating_adjustments USING btree (tenant_id, created_by);
CREATE INDEX rating_adjustments_order_idx ON rating_adjustments USING btree (tenant_id, created_at, id);
CREATE INDEX rating_adjustments_user_idx ON rating_adjustments USING btree (tenant_id, user_id);

CREATE TRIGGER rating_adjustments_dirty AFTER INSERT OR DELETE OR UPDATE ON rating_adjustments FOR EACH ROW EXECUTE FUNCTION rating_source_dirty();
