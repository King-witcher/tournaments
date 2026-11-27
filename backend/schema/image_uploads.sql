-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table image_uploads (
    id bigint generated always as identity not null,
    tenant_id bigint,
    tournament_id bigint,
    object_key text not null,
    content_type text not null,
    size integer not null,
    uploaded_by bigint,
    upload_expires_at timestamp with time zone not null,
    created_at timestamp with time zone default now() not null,
    -- A foto de perfil desta conta (com tenant_id nulo); nulo: o logo ou a capa da comunidade.
    user_id bigint,
    -- O que o upload vira: logo, tenant_cover (a capa da comunidade), tournament_cover (a capa de tournament_id), avatar (a foto de user_id) ou rules (imagem das regras, pedida em tournament_id e registrada na comunidade).
    kind text not null,
    constraint image_uploads_pkey PRIMARY KEY (id),
    constraint image_uploads_object_key_key UNIQUE (object_key),
    constraint image_uploads_tenant_id_fkey FOREIGN KEY (tenant_id) REFERENCES tenants(id) ON DELETE CASCADE,
    constraint image_uploads_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint image_uploads_tenant_id_uploaded_by_fkey FOREIGN KEY (tenant_id, uploaded_by) REFERENCES tenant_members(tenant_id, user_id) ON DELETE SET NULL (uploaded_by),
    constraint image_uploads_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    constraint image_uploads_content_type_check CHECK (content_type = ANY (ARRAY['image/webp'::text, 'image/jpeg'::text])),
    constraint image_uploads_kind CHECK (kind = ANY (ARRAY['logo'::text, 'tenant_cover'::text, 'tournament_cover'::text, 'avatar'::text, 'rules'::text])),
    constraint image_uploads_object_key CHECK (object_key ~ (
    CASE kind
        WHEN 'avatar'::text THEN '^avatars/'::text
        WHEN 'logo'::text THEN '^logos/[a-z0-9]+(-[a-z0-9]+)*/'::text
        WHEN 'tenant_cover'::text THEN '^covers/[a-z0-9]+(-[a-z0-9]+)*/'::text
        WHEN 'tournament_cover'::text THEN '^covers/[a-z0-9]+(-[a-z0-9]+)*/[a-z0-9]+(-[a-z0-9]+)*/'::text
        ELSE '^rules/[a-z0-9]+(-[a-z0-9]+)*/'::text
    END || '[1-9A-HJ-NP-Za-km-z]{22}\.(webp|jpg)$'::text)),
    constraint image_uploads_scope CHECK ((tenant_id IS NULL) = (kind = 'avatar'::text) AND (user_id IS NOT NULL) = (kind = 'avatar'::text) AND (tournament_id IS NULL) = (kind = ANY (ARRAY['logo'::text, 'tenant_cover'::text, 'avatar'::text])) AND (kind <> 'avatar'::text OR NOT uploaded_by IS DISTINCT FROM user_id)),
    constraint image_uploads_size_check CHECK (size >= 1 AND size <= 1048576),
    constraint image_uploads_upload_expires CHECK (upload_expires_at > created_at)
);

CREATE INDEX image_uploads_tournament_idx ON image_uploads USING btree (tenant_id, tournament_id) WHERE (tournament_id IS NOT NULL);
CREATE INDEX image_uploads_uploaded_by_idx ON image_uploads USING btree (uploaded_by, created_at) WHERE (uploaded_by IS NOT NULL);
CREATE INDEX image_uploads_user_idx ON image_uploads USING btree (user_id) WHERE (user_id IS NOT NULL);

CREATE TRIGGER image_uploads_deleted AFTER DELETE ON image_uploads FOR EACH ROW EXECUTE FUNCTION image_uploads_deleted();

CREATE OR REPLACE FUNCTION image_uploads_deleted()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if not exists (select 1 from tenants
                   where logo_key = old.object_key or cover_key = old.object_key)
       and not exists (select 1 from tournaments where cover_key = old.object_key)
       and not exists (select 1 from users where avatar_key = old.object_key)
       and not exists (select 1 from rules_images where object_key = old.object_key)
    then
        perform image_released(old.object_key, old.upload_expires_at);
    end if;
    return null;
end $function$;
