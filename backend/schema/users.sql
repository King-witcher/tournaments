-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table users (
    id bigint generated always as identity not null,
    display_name text not null,
    avatar_url text,
    locale text default 'pt'::text not null,
    created_at timestamp with time zone default now() not null,
    email text,
    deletion_due_at timestamp with time zone,
    deleted_at timestamp with time zone,
    -- Quando saiu o lembrete da exclusão agendada; nulo: ainda não saiu (ou não há exclusão).
    deletion_reminded_at timestamp with time zone,
    -- Nome do objeto da foto enviada no bucket público (avatars/<aleatório>.<ext>); nulo: sem foto (vale o avatar do Discord, se houver).
    avatar_key text,
    -- Vê a área de administração do site (/admin). Só muda por SQL manual.
    is_superadmin boolean default false not null,
    -- Quando a pessoa aceitou os Termos de uso, ao criar a conta; nulo: conta de antes dos termos (28/11/2026).
    terms_accepted_at timestamp with time zone,
    constraint users_pkey PRIMARY KEY (id),
    constraint users_avatar_key_key UNIQUE (avatar_key),
    constraint users_email_key UNIQUE (email),
    constraint users_avatar_key CHECK (avatar_key ~ '^avatars/[1-9A-HJ-NP-Za-km-z]{22}\.(webp|jpg)$'::text),
    constraint users_avatar_url_https CHECK (avatar_url ~~ 'https://%'::text),
    constraint users_deleted_avatar CHECK (deleted_at IS NULL OR avatar_key IS NULL),
    constraint users_deleted_check CHECK (deleted_at IS NULL OR email IS NULL AND avatar_url IS NULL AND deletion_due_at IS NULL),
    constraint users_deletion_reminded_scheduled CHECK (deletion_reminded_at IS NULL OR deletion_due_at IS NOT NULL),
    constraint users_display_name_check CHECK ((display_name = ''::text) = (deleted_at IS NOT NULL)),
    constraint users_email_format CHECK (length(email) <= 254 AND email ~ '^[a-z0-9._-]+(\+[a-z0-9._+-]+)?@[a-z0-9-]+(\.[a-z0-9-]+)+$'::text),
    constraint users_locale_check CHECK (locale = ANY (ARRAY['pt'::text, 'es'::text, 'en'::text]))
);

CREATE INDEX users_deletion_due_idx ON users USING btree (deletion_due_at) WHERE (deletion_due_at IS NOT NULL);

CREATE TRIGGER users_avatar_released AFTER DELETE OR UPDATE OF avatar_key ON users FOR EACH ROW EXECUTE FUNCTION users_avatar_released();
CREATE TRIGGER users_delete_guard BEFORE DELETE ON users FOR EACH ROW EXECUTE FUNCTION users_delete_guard();
CREATE TRIGGER users_deleted_audit AFTER UPDATE OF deleted_at ON users FOR EACH ROW WHEN (old.deleted_at IS NULL AND new.deleted_at IS NOT NULL) EXECUTE FUNCTION users_deleted_audit();
CREATE CONSTRAINT TRIGGER users_deleted_clean AFTER UPDATE OF deleted_at ON users DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (new.deleted_at IS NOT NULL) EXECUTE FUNCTION users_deleted_clean();
CREATE TRIGGER users_deleted_feedback AFTER UPDATE OF deleted_at ON users FOR EACH ROW WHEN (old.deleted_at IS NULL AND new.deleted_at IS NOT NULL) EXECUTE FUNCTION users_deleted_feedback();
CREATE TRIGGER users_deleted_final BEFORE UPDATE OF deleted_at ON users FOR EACH ROW WHEN (old.deleted_at IS NOT NULL AND new.deleted_at IS DISTINCT FROM old.deleted_at) EXECUTE FUNCTION users_deleted_final();
CREATE TRIGGER users_deletion_owner BEFORE UPDATE OF deletion_due_at ON users FOR EACH ROW WHEN (new.deletion_due_at IS NOT NULL) EXECUTE FUNCTION users_deletion_owner();
CREATE TRIGGER users_email_required_by_password BEFORE UPDATE OF email ON users FOR EACH ROW WHEN (new.email IS NULL AND old.email IS NOT NULL) EXECUTE FUNCTION users_email_required_by_password();

CREATE OR REPLACE FUNCTION users_avatar_released()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if old.avatar_key is not null
       and (tg_op = 'DELETE' or new.avatar_key is distinct from old.avatar_key)
    then
        perform image_released(old.avatar_key, now() + interval '10 minutes');
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION users_delete_guard()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from tenant_members where user_id = old.id and role = 'owner') then
        raise exception 'usuário % é owner de um tenant', old.id
            using errcode = 'foreign_key_violation', constraint = 'users_owner_delete';
    end if;
    if exists (select 1 from participants p
               where p.user_id = old.id and tournament_started(p.tournament_id)) then
        raise exception 'usuário % participou de torneio iniciado', old.id
            using errcode = 'foreign_key_violation', constraint = 'users_participant_delete';
    end if;
    return old;
end $function$;

CREATE OR REPLACE FUNCTION users_deleted_audit()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    update audit_events set ip = null, user_agent = null
    where target_type = 'user' and target_id = new.id
      and (ip is not null or user_agent is not null);
    return null;
end $function$;

CREATE OR REPLACE FUNCTION users_deleted_clean()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if not exists (select 1 from users where id = new.id and deleted_at is not null) then
        return null;
    end if;
    if exists (select 1 from user_identities where user_id = new.id)
       or exists (select 1 from password_credentials where user_id = new.id)
       or exists (select 1 from push_subscriptions where user_id = new.id)
    then
        raise exception 'conta excluída % com login ou inscrição de push', new.id
            using errcode = 'check_violation', constraint = 'users_deleted_logins';
    end if;
    if exists (select 1 from tenant_members
               where user_id = new.id and (left_at is null or nickname <> ''))
    then
        raise exception 'conta excluída % ainda é membro ou tem apelido', new.id
            using errcode = 'check_violation', constraint = 'users_deleted_members';
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION users_deleted_feedback()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    update feedback set author_id = null where author_id = new.id;
    update feedback set assignee_id = null where assignee_id = new.id;
    delete from feedback_images where uploaded_by = new.id and feedback_id is null;
    update feedback_images set uploaded_by = null where uploaded_by = new.id;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION users_deleted_final()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    raise exception 'conta % já foi excluída', old.id
        using errcode = 'check_violation', constraint = 'users_deleted_final';
end $function$;

CREATE OR REPLACE FUNCTION users_deletion_owner()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from tenant_members where user_id = new.id and role = 'owner') then
        raise exception 'usuário % é owner e não agenda a exclusão da conta', new.id
            using errcode = 'check_violation', constraint = 'users_deletion_owner';
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION users_email_required_by_password()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from password_credentials where user_id = new.id) then
        raise exception 'usuário % tem senha e não pode ficar sem email', new.id
            using errcode = 'check_violation', constraint = 'password_credentials_email_required';
    end if;
    return new;
end $function$;
