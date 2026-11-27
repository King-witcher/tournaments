-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table outbox (
    id bigint generated always as identity not null,
    xact xid8 default pg_current_xact_id() not null,
    event jsonb not null,
    created_at timestamp with time zone default now() not null,
    origin text,
    constraint outbox_pkey PRIMARY KEY (id),
    constraint outbox_event_shape CHECK (outbox_event_valid(event)),
    constraint outbox_origin_format CHECK (origin ~ '^[A-Za-z0-9_-]{16,64}$'::text)
);

CREATE UNIQUE INDEX outbox_once_per_xact ON outbox USING btree (xact, md5((event)::text));

CREATE OR REPLACE FUNCTION outbox_event_valid(event jsonb)
 RETURNS boolean
 LANGUAGE sql
 IMMUTABLE
AS $function$
    select coalesce(
        jsonb_typeof(event) = 'object'
        and event ->> 'kind' in
            ('tenant', 'tournament', 'me', 'access_lost', 'sessions_ended', 'notice',
             'announce', 'unread', 'moved'),
        false)
$function$;
