-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table tickets (
    id bigint generated always as identity not null,
    tenant_id bigint not null,
    tournament_id bigint not null,
    number integer not null,
    title text not null,
    author_id bigint,
    status text default 'open'::text not null,
    match_stage smallint,
    match_key text,
    assignee_id bigint,
    assigned_at timestamp with time zone,
    closed_by bigint,
    closed_at timestamp with time zone,
    created_at timestamp with time zone default now() not null,
    -- Quando quem abriu reabriu o chamado pela última vez; nulo se nunca reabriu.
    author_reopened_at timestamp with time zone,
    constraint tickets_pkey PRIMARY KEY (id),
    constraint tickets_tenant_id_id_key UNIQUE (tenant_id, id),
    constraint tickets_tournament_id_number_key UNIQUE (tournament_id, number),
    constraint tickets_tenant_id_assignee_id_fkey FOREIGN KEY (tenant_id, assignee_id) REFERENCES tenant_members(tenant_id, user_id) ON DELETE SET NULL (assignee_id),
    constraint tickets_tenant_id_author_id_fkey FOREIGN KEY (tenant_id, author_id) REFERENCES tenant_members(tenant_id, user_id) ON DELETE SET NULL (author_id),
    constraint tickets_tenant_id_closed_by_fkey FOREIGN KEY (tenant_id, closed_by) REFERENCES tenant_members(tenant_id, user_id) ON DELETE SET NULL (closed_by),
    constraint tickets_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint tickets_assigned CHECK (assignee_id IS NULL OR assigned_at IS NOT NULL),
    constraint tickets_closed CHECK ((status = 'closed'::text) = (closed_at IS NOT NULL) AND (closed_at IS NOT NULL OR closed_by IS NULL)),
    constraint tickets_match CHECK ((match_stage IS NULL) = (match_key IS NULL) AND match_stage >= 1),
    constraint tickets_match_key_check CHECK (match_key ~ '^(wb|lb|gf|rr|sw|pl)-[1-9][0-9]*-[1-9][0-9]*$'::text),
    constraint tickets_number_check CHECK (number >= 1),
    constraint tickets_status_check CHECK (status = ANY (ARRAY['open'::text, 'closed'::text])),
    constraint tickets_title CHECK (char_length(title) >= 1 AND char_length(title) <= 120 AND title = btrim(title))
);

CREATE INDEX tickets_author_idx ON tickets USING btree (tenant_id, author_id) WHERE (author_id IS NOT NULL);
CREATE INDEX tickets_open_idx ON tickets USING btree (tournament_id) WHERE (status = 'open'::text);

CREATE TRIGGER tickets_guard BEFORE INSERT OR UPDATE ON tickets FOR EACH ROW EXECUTE FUNCTION tickets_guard();

CREATE OR REPLACE FUNCTION tickets_guard()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
declare
    mutable text[] := array['status', 'assignee_id', 'assigned_at', 'closed_by', 'closed_at',
                            'author_id', 'author_reopened_at'];
begin
    if tg_op = 'UPDATE' and (
        to_jsonb(new) - mutable <> to_jsonb(old) - mutable
        or (new.author_id is distinct from old.author_id and new.author_id is not null))
    then
        raise exception 'chamado % só muda de estado e de quem assumiu', old.id
            using errcode = 'check_violation', constraint = 'tickets_immutable';
    end if;
    if new.assignee_id is not null
       and new.assignee_id is distinct from (case when tg_op = 'UPDATE' then old.assignee_id end)
       and not exists (select 1 from tenant_members
                       where tenant_id = new.tenant_id and user_id = new.assignee_id
                         and left_at is null and role in ('organizer', 'owner'))
    then
        raise exception 'quem assume o chamado % não é da organização', new.number
            using errcode = 'check_violation', constraint = 'tickets_assignee_staff';
    end if;
    return new;
end $function$;
