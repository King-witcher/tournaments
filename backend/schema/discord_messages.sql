-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table discord_messages (
    id bigint generated always as identity not null,
    tenant_id bigint not null,
    code text not null,
    params jsonb not null,
    path text not null,
    users bigint[] default '{}'::bigint[] not null,
    merge_key text,
    attempts smallint default 0 not null,
    not_before timestamp with time zone default now() not null,
    created_at timestamp with time zone default now() not null,
    constraint discord_messages_pkey PRIMARY KEY (id),
    constraint discord_messages_tenant_id_fkey FOREIGN KEY (tenant_id) REFERENCES discord_webhooks(tenant_id) ON DELETE CASCADE,
    constraint discord_messages_attempts_range CHECK (attempts >= 0 AND attempts <= 20),
    constraint discord_messages_code_format CHECK (code ~ '^[a-z_]+(\.[a-z_]+)+$'::text),
    constraint discord_messages_params_object CHECK (jsonb_typeof(params) = 'object'::text),
    constraint discord_messages_path_format CHECK (path ~ '^/[^ ]*$'::text)
);

CREATE INDEX discord_messages_due ON discord_messages USING btree (id) INCLUDE (tenant_id, not_before);
CREATE UNIQUE INDEX discord_messages_merge ON discord_messages USING btree (tenant_id, merge_key) WHERE (merge_key IS NOT NULL);
