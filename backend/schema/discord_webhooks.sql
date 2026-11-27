-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table discord_webhooks (
    tenant_id bigint not null,
    webhook_id text not null,
    token text not null,
    events text[] not null,
    mention_players boolean not null,
    locale text not null,
    broken_at timestamp with time zone,
    retry_at timestamp with time zone,
    created_at timestamp with time zone default now() not null,
    updated_at timestamp with time zone default now() not null,
    constraint discord_webhooks_pkey PRIMARY KEY (tenant_id),
    constraint discord_webhooks_tenant_id_fkey FOREIGN KEY (tenant_id) REFERENCES tenants(id) ON DELETE CASCADE,
    constraint discord_webhooks_events_valid CHECK (discord_events_valid(events)),
    constraint discord_webhooks_id_format CHECK (webhook_id ~ '^[0-9]{1,20}$'::text),
    constraint discord_webhooks_locale_check CHECK (locale = ANY (ARRAY['pt'::text, 'es'::text, 'en'::text])),
    constraint discord_webhooks_token_format CHECK (token ~ '^[A-Za-z0-9_-]{20,100}$'::text)
);

CREATE OR REPLACE FUNCTION discord_events_valid(events text[])
 RETURNS boolean
 LANGUAGE sql
 IMMUTABLE
AS $function$
    select coalesce(
        cardinality(events) <= 32
        and not exists (
            select 1 from unnest(events) as e
            where e is null or e !~ '^[a-z_]+(\.[a-z_]+)+$')
        and (select count(distinct e) = cardinality(events) from unnest(events) as e),
        false)
$function$;
