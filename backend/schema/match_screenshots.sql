-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table match_screenshots (
    id bigint generated always as identity not null,
    tenant_id bigint not null,
    tournament_id bigint not null,
    stage smallint not null,
    match_key text not null,
    number smallint not null,
    object_key text not null,
    content_type text not null,
    size integer not null,
    uploaded_by bigint,
    created_at timestamp with time zone default now() not null,
    attached_at timestamp with time zone,
    -- Até quando a URL de upload do objeto vale.
    upload_expires_at timestamp with time zone not null,
    constraint match_screenshots_pkey PRIMARY KEY (id),
    constraint match_screenshots_object_key_key UNIQUE (object_key),
    constraint match_screenshots_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint match_screenshots_tenant_id_uploaded_by_fkey FOREIGN KEY (tenant_id, uploaded_by) REFERENCES tenant_members(tenant_id, user_id) ON DELETE SET NULL (uploaded_by),
    constraint match_screenshots_tournament_id_stage_fkey FOREIGN KEY (tournament_id, stage) REFERENCES tournament_stages(tournament_id, "position"),
    constraint match_screenshots_content_type_check CHECK (content_type = ANY (ARRAY['image/webp'::text, 'image/jpeg'::text])),
    constraint match_screenshots_extension CHECK ((content_type = 'image/webp'::text) = (object_key ~~ '%.webp'::text)),
    constraint match_screenshots_match_key_check CHECK (match_key ~ '^(wb|lb|gf|rr|sw|pl)-[1-9][0-9]*-[1-9][0-9]*$'::text),
    constraint match_screenshots_number_check CHECK (number >= 1 AND number <= 255),
    constraint match_screenshots_object_key CHECK (object_key ~ (((('^screenshots/[a-z0-9]+(-[a-z0-9]+)*/[a-z0-9]+(-[a-z0-9]+)*/'::text || match_key) || '/mapa-'::text) || number) || '-[1-9A-HJ-NP-Za-km-z]{22}\.(webp|jpg)$'::text)),
    constraint match_screenshots_size_check CHECK (size >= 1 AND size <= 2097152),
    constraint match_screenshots_upload_expires CHECK (upload_expires_at > created_at)
);

CREATE INDEX match_screenshots_game_idx ON match_screenshots USING btree (tournament_id, stage, match_key, number);
CREATE UNIQUE INDEX match_screenshots_one_per_person ON match_screenshots USING btree (tournament_id, stage, match_key, number, uploaded_by) WHERE (attached_at IS NOT NULL);
CREATE INDEX match_screenshots_pending_idx ON match_screenshots USING btree (created_at) WHERE (attached_at IS NULL);
CREATE INDEX match_screenshots_uploaded_by_idx ON match_screenshots USING btree (tenant_id, uploaded_by) WHERE (uploaded_by IS NOT NULL);

CREATE TRIGGER match_screenshots_deleted AFTER DELETE ON match_screenshots FOR EACH ROW EXECUTE FUNCTION match_screenshots_deleted();
CREATE TRIGGER match_screenshots_guard BEFORE INSERT OR UPDATE ON match_screenshots FOR EACH ROW EXECUTE FUNCTION match_screenshots_guard();

CREATE OR REPLACE FUNCTION match_screenshots_deleted()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    insert into screenshot_deletions (object_key, upload_expires_at)
    values (old.object_key, old.upload_expires_at)
    on conflict (object_key) do nothing;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION match_screenshots_guard()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if tg_op = 'INSERT' and not exists (
        select 1 from tournaments
        where id = new.tournament_id and status in ('in_progress', 'finished'))
    then
        raise exception 'screenshot em torneio não iniciado (%)', new.tournament_id
            using errcode = 'check_violation', constraint = 'match_screenshots_started';
    end if;
    if tg_op = 'UPDATE'
       and (new.tenant_id, new.tournament_id, new.stage, new.match_key, new.number,
            new.object_key, new.content_type, new.size, new.upload_expires_at)
           is distinct from
           (old.tenant_id, old.tournament_id, old.stage, old.match_key, old.number,
            old.object_key, old.content_type, old.size, old.upload_expires_at)
    then
        raise exception 'screenshot % não muda de mapa nem de objeto', old.id
            using errcode = 'check_violation', constraint = 'match_screenshots_immutable';
    end if;
    return new;
end $function$;
