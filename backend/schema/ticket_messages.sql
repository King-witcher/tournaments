-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table ticket_messages (
    id bigint generated always as identity not null,
    tenant_id bigint not null,
    ticket_id bigint not null,
    author_id bigint,
    by_author boolean not null,
    body text not null,
    created_at timestamp with time zone default now() not null,
    constraint ticket_messages_pkey PRIMARY KEY (id),
    constraint ticket_messages_tenant_id_id_key UNIQUE (tenant_id, id),
    constraint ticket_messages_tenant_id_author_id_fkey FOREIGN KEY (tenant_id, author_id) REFERENCES tenant_members(tenant_id, user_id) ON DELETE SET NULL (author_id),
    constraint ticket_messages_tenant_id_ticket_id_fkey FOREIGN KEY (tenant_id, ticket_id) REFERENCES tickets(tenant_id, id) ON DELETE CASCADE,
    constraint ticket_messages_body CHECK (char_length(body) >= 1 AND char_length(body) <= 4000 AND body = btrim(body))
);

CREATE INDEX ticket_messages_author_idx ON ticket_messages USING btree (author_id, created_at) WHERE (author_id IS NOT NULL);
CREATE INDEX ticket_messages_ticket_idx ON ticket_messages USING btree (ticket_id, id);

CREATE TRIGGER ticket_messages_guard BEFORE INSERT OR UPDATE ON ticket_messages FOR EACH ROW EXECUTE FUNCTION ticket_messages_guard();

CREATE OR REPLACE FUNCTION ticket_messages_guard()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
declare
    ticket tickets;
begin
    if tg_op = 'UPDATE' then
        if old.author_id is not null and new.author_id is null
           and to_jsonb(new) - 'author_id' = to_jsonb(old) - 'author_id' then
            return new;
        end if;
        raise exception 'mensagem % não muda', old.id
            using errcode = 'check_violation', constraint = 'ticket_messages_immutable';
    end if;
    select * into ticket from tickets where id = new.ticket_id;
    if ticket.status <> 'open' then
        raise exception 'mensagem no chamado fechado %', ticket.number
            using errcode = 'check_violation', constraint = 'ticket_messages_open';
    end if;
    if new.by_author <> (new.author_id is not distinct from ticket.author_id) then
        raise exception 'mensagem % com o autor trocado', new.id
            using errcode = 'check_violation', constraint = 'ticket_messages_by_author';
    end if;
    return new;
end $function$;
