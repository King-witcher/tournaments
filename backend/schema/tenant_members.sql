-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table tenant_members (
    tenant_id bigint not null,
    user_id bigint not null,
    role text not null,
    nickname text not null,
    joined_at timestamp with time zone default now() not null,
    left_at timestamp with time zone,
    removed_by bigint,
    constraint tenant_members_pkey PRIMARY KEY (tenant_id, user_id),
    constraint tenant_members_removed_by_fkey FOREIGN KEY (tenant_id, removed_by) REFERENCES tenant_members(tenant_id, user_id) ON DELETE SET NULL (removed_by),
    constraint tenant_members_tenant_id_fkey FOREIGN KEY (tenant_id) REFERENCES tenants(id) ON DELETE CASCADE,
    constraint tenant_members_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    constraint tenant_members_nickname_check CHECK (length(nickname) <= 32),
    constraint tenant_members_owner_active CHECK (role <> 'owner'::text OR left_at IS NULL),
    constraint tenant_members_removed_by_check CHECK (removed_by IS NULL OR left_at IS NOT NULL AND removed_by <> user_id),
    constraint tenant_members_role_check CHECK (role = ANY (ARRAY['owner'::text, 'organizer'::text, 'player'::text]))
);

CREATE UNIQUE INDEX tenant_members_one_owner_idx ON tenant_members USING btree (tenant_id) WHERE (role = 'owner'::text);
CREATE INDEX tenant_members_removed_by_idx ON tenant_members USING btree (tenant_id, removed_by) WHERE (removed_by IS NOT NULL);
CREATE INDEX tenant_members_user_id_idx ON tenant_members USING btree (user_id, role);

CREATE CONSTRAINT TRIGGER tenant_members_deleted_user AFTER INSERT OR UPDATE OF nickname, left_at ON tenant_members DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION tenant_members_deleted_user();
CREATE CONSTRAINT TRIGGER tenant_members_deletion_by_owner AFTER UPDATE OF role ON tenant_members DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (old.role = 'owner'::text AND new.role <> 'owner'::text) EXECUTE FUNCTION tenant_members_deletion_by_owner();
CREATE TRIGGER tenant_members_leave_guard BEFORE UPDATE OF left_at ON tenant_members FOR EACH ROW WHEN (old.left_at IS NULL AND new.left_at IS NOT NULL) EXECUTE FUNCTION tenant_members_leave_guard();
CREATE TRIGGER tenant_members_owner_deleting BEFORE INSERT OR UPDATE OF role ON tenant_members FOR EACH ROW WHEN (new.role = 'owner'::text) EXECUTE FUNCTION tenant_members_owner_deleting();
CREATE CONSTRAINT TRIGGER tenant_members_owner_required AFTER DELETE OR UPDATE ON tenant_members DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (old.role = 'owner'::text) EXECUTE FUNCTION tenant_members_owner_required();

CREATE OR REPLACE FUNCTION tenant_members_deleted_user()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
declare
    member record;
begin
    select u.deleted_at is not null as deleted, m.nickname, m.left_at
      into member
      from tenant_members m
      join users u on u.id = m.user_id
     where m.tenant_id = new.tenant_id and m.user_id = new.user_id;
    if not found then
        return null;
    end if;
    if (member.nickname = '') <> member.deleted then
        raise exception 'apelido vazio é só de conta excluída (membro %)', new.user_id
            using errcode = 'check_violation', constraint = 'tenant_members_nickname_deleted';
    end if;
    if member.deleted and member.left_at is null then
        raise exception 'conta excluída % não é membro ativo', new.user_id
            using errcode = 'check_violation', constraint = 'tenant_members_user_deleted';
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tenant_members_deletion_by_owner()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    perform check_tenant_deletion_owner(old.tenant_id);
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tenant_members_leave_guard()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    perform 1 from tournaments
    where tenant_id = new.tenant_id and status <> 'finished'
    order by id
    for no key update;
    if exists (select 1 from participants
               where tenant_id = new.tenant_id and user_id = new.user_id
                 and not tournament_started(tournament_id))
    then
        raise exception 'membro % sai inscrito em torneio que não começou', new.user_id
            using errcode = 'check_violation', constraint = 'tenant_members_left_registered';
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION tenant_members_owner_deleting()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from users where id = new.user_id and deletion_due_at is not null) then
        raise exception 'usuário % tem a exclusão da conta agendada e não vira owner', new.user_id
            using errcode = 'check_violation', constraint = 'tenant_members_owner_deleting';
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION tenant_members_owner_required()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    perform check_tenant_owner(old.tenant_id);
    return null;
end $function$;
