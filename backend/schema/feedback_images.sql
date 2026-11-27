-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table feedback_images (
    id bigint generated always as identity not null,
    feedback_id bigint,
    uploaded_by bigint,
    object_key text not null,
    content_type text not null,
    size integer not null,
    position smallint,
    upload_expires_at timestamp with time zone not null,
    created_at timestamp with time zone default now() not null,
    constraint feedback_images_pkey PRIMARY KEY (id),
    constraint feedback_images_object_key_key UNIQUE (object_key),
    constraint feedback_images_one_per_position UNIQUE (feedback_id, "position"),
    constraint feedback_images_feedback_id_fkey FOREIGN KEY (feedback_id) REFERENCES feedback(id) ON DELETE CASCADE,
    constraint feedback_images_uploaded_by_fkey FOREIGN KEY (uploaded_by) REFERENCES users(id) ON DELETE SET NULL,
    constraint feedback_images_content_type_check CHECK (content_type = ANY (ARRAY['image/webp'::text, 'image/jpeg'::text])),
    constraint feedback_images_object_key_check CHECK (object_key ~ '^feedback/[1-9A-HJ-NP-Za-km-z]{22}\.(webp|jpg)$'::text),
    constraint feedback_images_position CHECK ((feedback_id IS NULL) = ("position" IS NULL)),
    constraint feedback_images_position_check CHECK ("position" >= 1 AND "position" <= 3),
    constraint feedback_images_size_check CHECK (size >= 1 AND size <= 2097152),
    constraint feedback_images_upload_expires CHECK (upload_expires_at > created_at)
);

CREATE INDEX feedback_images_pending_idx ON feedback_images USING btree (created_at) WHERE (feedback_id IS NULL);
CREATE INDEX feedback_images_uploaded_by_idx ON feedback_images USING btree (uploaded_by) WHERE (uploaded_by IS NOT NULL);

CREATE TRIGGER feedback_images_deleted AFTER DELETE ON feedback_images FOR EACH ROW EXECUTE FUNCTION feedback_images_deleted();
CREATE TRIGGER feedback_images_guard BEFORE UPDATE ON feedback_images FOR EACH ROW EXECUTE FUNCTION feedback_images_guard();

CREATE OR REPLACE FUNCTION feedback_images_deleted()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    insert into feedback_image_deletions (object_key, upload_expires_at)
    values (old.object_key, old.upload_expires_at)
    on conflict (object_key) do nothing;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION feedback_images_guard()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if to_jsonb(new) - 'uploaded_by' - 'feedback_id' - 'position'
       is distinct from to_jsonb(old) - 'uploaded_by' - 'feedback_id' - 'position'
       or (old.feedback_id is not null
           and (new.feedback_id, new.position) is distinct from (old.feedback_id, old.position))
       or new.uploaded_by is distinct from old.uploaded_by and new.uploaded_by is not null
    then
        raise exception 'imagem de feedback % não muda', old.id
            using errcode = 'check_violation', constraint = 'feedback_images_immutable';
    end if;
    return new;
end $function$;
