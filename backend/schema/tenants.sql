-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table tenants (
    id bigint generated always as identity not null,
    slug text not null,
    name text not null,
    created_at timestamp with time zone default now() not null,
    deletion_due_at timestamp with time zone,
    deletion_requested_by bigint,
    -- Quando o owner recebeu o aviso da exclusão agendada; nulo: ainda não recebeu (ou não há exclusão).
    deletion_reminded_at timestamp with time zone,
    -- Nome do objeto do logo no bucket público (logos/<comunidade quando foi enviado>/<aleatório>.<ext>); nulo: sem logo.
    logo_key text,
    -- Descrição em texto simples, em um idioma só; nulo: sem descrição.
    description text,
    invite_token text not null,
    -- Nome do objeto da capa da comunidade no bucket público (covers/<comunidade quando foi enviada>/<aleatório>.<ext>); nulo: sem capa.
    cover_key text,
    constraint tenants_pkey PRIMARY KEY (id),
    constraint tenants_cover_key_key UNIQUE (cover_key),
    constraint tenants_invite_token_key UNIQUE (invite_token),
    constraint tenants_logo_key_key UNIQUE (logo_key),
    constraint tenants_slug_key UNIQUE (slug),
    constraint tenants_deletion_requested_by_fkey FOREIGN KEY (id, deletion_requested_by) REFERENCES tenant_members(tenant_id, user_id),
    constraint tenants_cover_key CHECK (cover_key ~ '^covers/[a-z0-9]+(-[a-z0-9]+)*/[1-9A-HJ-NP-Za-km-z]{22}\.(webp|jpg)$'::text),
    constraint tenants_deletion_check CHECK ((deletion_due_at IS NULL) = (deletion_requested_by IS NULL)),
    constraint tenants_deletion_reminded_scheduled CHECK (deletion_reminded_at IS NULL OR deletion_due_at IS NOT NULL),
    constraint tenants_description CHECK (description <> ''::text AND length(description) <= 2000),
    constraint tenants_invite_token_format CHECK (invite_token ~ '^([1-9A-HJ-NP-Za-km-z]{22}|[2-9a-hjkmnp-z]{8})$'::text),
    constraint tenants_logo_key CHECK (logo_key ~ '^logos/[a-z0-9]+(-[a-z0-9]+)*/[1-9A-HJ-NP-Za-km-z]{22}\.(webp|jpg)$'::text),
    constraint tenants_name_check CHECK (length(name) >= 1 AND length(name) <= 64),
    constraint tenants_slug_check CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'::text AND length(slug) >= 3 AND length(slug) <= 32)
);

CREATE INDEX tenants_deletion_due_idx ON tenants USING btree (deletion_due_at) WHERE (deletion_due_at IS NOT NULL);

CREATE TRIGGER tenants_cover_released AFTER DELETE OR UPDATE OF cover_key ON tenants FOR EACH ROW EXECUTE FUNCTION tenants_cover_released();
CREATE CONSTRAINT TRIGGER tenants_deletion_by_owner AFTER INSERT OR UPDATE OF deletion_requested_by ON tenants DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (new.deletion_requested_by IS NOT NULL) EXECUTE FUNCTION tenants_deletion_by_owner();
CREATE TRIGGER tenants_deletion_in_progress BEFORE INSERT OR UPDATE OF deletion_due_at ON tenants FOR EACH ROW WHEN (new.deletion_due_at IS NOT NULL) EXECUTE FUNCTION tenants_deletion_in_progress();
CREATE TRIGGER tenants_invite_token_taken BEFORE INSERT OR UPDATE OF invite_token ON tenants FOR EACH ROW EXECUTE FUNCTION invite_token_not_in_other_table();
CREATE TRIGGER tenants_logo_released AFTER DELETE OR UPDATE OF logo_key ON tenants FOR EACH ROW EXECUTE FUNCTION tenants_logo_released();
CREATE CONSTRAINT TRIGGER tenants_owner_required AFTER INSERT ON tenants DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION tenants_owner_required();
CREATE TRIGGER tenants_slug_moved AFTER UPDATE OF slug ON tenants FOR EACH ROW WHEN (old.slug IS DISTINCT FROM new.slug) EXECUTE FUNCTION tenants_slug_moved();

CREATE OR REPLACE FUNCTION tenants_cover_released()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if old.cover_key is not null
       and (tg_op = 'DELETE' or new.cover_key is distinct from old.cover_key)
    then
        perform image_released(old.cover_key, now() + interval '10 minutes');
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tenants_deletion_by_owner()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    perform check_tenant_deletion_owner(new.id);
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tenants_deletion_in_progress()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from tournaments where tenant_id = new.id and status = 'in_progress') then
        raise exception 'tenant % tem torneio em andamento e não agenda a exclusão', new.id
            using errcode = 'check_violation', constraint = 'tenants_deletion_in_progress';
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION tenants_logo_released()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if old.logo_key is not null
       and (tg_op = 'DELETE' or new.logo_key is distinct from old.logo_key)
    then
        perform image_released(old.logo_key, now() + interval '10 minutes');
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tenants_owner_required()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    perform check_tenant_owner(new.id);
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tenants_slug_moved()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
declare
    root text := '/' || old.slug;
    moved_to text := '/' || new.slug;
begin
    update notifications
    set notice = jsonb_set(notice, '{path}', to_jsonb(path_moved(notice ->> 'path', root, moved_to)))
    where user_id in (select user_id from tenant_members where tenant_id = new.id)
      and path_under(notice ->> 'path', root);
    -- merge_key é "{código}:{caminho}" (discord/queue.rs): avisos iguais se
    -- juntam com os que entrarem depois, já pelo caminho novo.
    update discord_messages
    set path = path_moved(path, root, moved_to),
        merge_key = case when merge_key is not null
                         then code || ':' || path_moved(path, root, moved_to) end
    where tenant_id = new.id and path_under(path, root);
    update outbox
    set event = jsonb_set(
            event,
            array[event ->> 'kind', 'path'],
            to_jsonb(path_moved(event #>> array[event ->> 'kind', 'path'], root, moved_to)))
    where event ->> 'kind' in ('notice', 'announce')
      and path_under(event #>> array[event ->> 'kind', 'path'], root);
    return null;
end $function$;
