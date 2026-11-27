-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table ticket_images (
    id bigint generated always as identity not null,
    tenant_id bigint not null,
    tournament_id bigint not null,
    message_id bigint,
    object_key text not null,
    content_type text not null,
    size integer not null,
    uploaded_by bigint,
    created_at timestamp with time zone default now() not null,
    upload_expires_at timestamp with time zone not null,
    attached_at timestamp with time zone,
    constraint ticket_images_pkey PRIMARY KEY (id),
    constraint ticket_images_object_key_key UNIQUE (object_key),
    constraint ticket_images_tenant_id_message_id_fkey FOREIGN KEY (tenant_id, message_id) REFERENCES ticket_messages(tenant_id, id) ON DELETE CASCADE,
    constraint ticket_images_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint ticket_images_tenant_id_uploaded_by_fkey FOREIGN KEY (tenant_id, uploaded_by) REFERENCES tenant_members(tenant_id, user_id) ON DELETE SET NULL (uploaded_by),
    constraint ticket_images_attached CHECK ((message_id IS NULL) = (attached_at IS NULL)),
    constraint ticket_images_content_type_check CHECK (content_type = ANY (ARRAY['image/webp'::text, 'image/jpeg'::text])),
    constraint ticket_images_extension CHECK ((content_type = 'image/webp'::text) = (object_key ~~ '%.webp'::text)),
    constraint ticket_images_object_key CHECK (object_key ~ ('^tickets/[a-z0-9]+(-[a-z0-9]+)*/[a-z0-9]+(-[a-z0-9]+)*/'::text || '[1-9A-HJ-NP-Za-km-z]{22}\.(webp|jpg)$'::text)),
    constraint ticket_images_size_check CHECK (size >= 1 AND size <= 2097152),
    constraint ticket_images_upload_expires CHECK (upload_expires_at > created_at)
);

CREATE INDEX ticket_images_message_idx ON ticket_images USING btree (message_id) WHERE (message_id IS NOT NULL);
CREATE INDEX ticket_images_pending_idx ON ticket_images USING btree (created_at) WHERE (message_id IS NULL);
CREATE INDEX ticket_images_uploaded_by_idx ON ticket_images USING btree (tenant_id, uploaded_by) WHERE (uploaded_by IS NOT NULL);

CREATE TRIGGER ticket_images_deleted AFTER DELETE ON ticket_images FOR EACH ROW EXECUTE FUNCTION ticket_images_deleted();
CREATE TRIGGER ticket_images_guard BEFORE INSERT OR UPDATE ON ticket_images FOR EACH ROW EXECUTE FUNCTION ticket_images_guard();

CREATE OR REPLACE FUNCTION ticket_images_deleted()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    insert into ticket_image_deletions (object_key, upload_expires_at)
    values (old.object_key, old.upload_expires_at)
    on conflict (object_key) do nothing;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION ticket_images_guard()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
declare
    mutable text[] := array['message_id', 'attached_at', 'uploaded_by'];
begin
    if tg_op = 'INSERT' and not exists (
        select 1 from tournaments t join tenants te on te.id = t.tenant_id
        where t.id = new.tournament_id
          and starts_with(new.object_key, 'tickets/' || te.slug || '/' || t.slug || '/'))
    then
        raise exception 'imagem % fora da pasta do torneio %', new.object_key, new.tournament_id
            using errcode = 'check_violation', constraint = 'ticket_images_object_key';
    end if;
    if tg_op = 'UPDATE' and (
        to_jsonb(new) - mutable <> to_jsonb(old) - mutable
        or (old.message_id is not null
            and (new.message_id, new.attached_at) is distinct from (old.message_id, old.attached_at))
        or (new.uploaded_by is distinct from old.uploaded_by and new.uploaded_by is not null))
    then
        raise exception 'imagem % não muda de objeto nem de mensagem', old.id
            using errcode = 'check_violation', constraint = 'ticket_images_immutable';
    end if;
    if new.message_id is not null
       and (tg_op = 'INSERT' or old.message_id is null) then
        if not exists (
            select 1 from ticket_messages m join tickets k on k.id = m.ticket_id
            where m.id = new.message_id and k.tournament_id = new.tournament_id
              and m.author_id is not distinct from new.uploaded_by)
        then
            raise exception 'imagem % numa mensagem de outro torneio ou de outra pessoa', new.id
                using errcode = 'check_violation', constraint = 'ticket_images_message';
        end if;
        if (select count(*) from ticket_images
            where message_id = new.message_id and id <> new.id) >= 4
        then
            raise exception 'mais de 4 imagens na mensagem %', new.message_id
                using errcode = 'check_violation', constraint = 'ticket_images_limit';
        end if;
    end if;
    return new;
end $function$;
