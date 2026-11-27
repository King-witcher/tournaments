-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table rules_images (
    id bigint generated always as identity not null,
    tenant_id bigint not null,
    object_key text not null,
    created_at timestamp with time zone default now() not null,
    constraint rules_images_pkey PRIMARY KEY (id),
    constraint rules_images_object_key_key UNIQUE (object_key),
    constraint rules_images_tenant_id_id_key UNIQUE (tenant_id, id),
    constraint rules_images_tenant_id_fkey FOREIGN KEY (tenant_id) REFERENCES tenants(id) ON DELETE CASCADE,
    constraint rules_images_object_key CHECK (object_key ~ '^rules/[a-z0-9]+(-[a-z0-9]+)*/[1-9A-HJ-NP-Za-km-z]{22}\.(webp|jpg)$'::text)
);

CREATE INDEX rules_images_unused_idx ON rules_images USING btree (tenant_id, created_at);

CREATE TRIGGER rules_images_released AFTER DELETE ON rules_images FOR EACH ROW EXECUTE FUNCTION rules_images_released();

CREATE OR REPLACE FUNCTION rules_images_released()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    perform image_released(old.object_key, now() + interval '10 minutes');
    return null;
end $function$;
