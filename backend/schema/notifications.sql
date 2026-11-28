-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table notifications (
    id bigint generated always as identity not null,
    user_id bigint not null,
    notice jsonb not null,
    created_at timestamp with time zone default now() not null,
    read_at timestamp with time zone,
    constraint notifications_pkey PRIMARY KEY (id),
    constraint notifications_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    constraint notifications_notice_valid CHECK (notification_notice_valid(notice))
);

CREATE INDEX notifications_by_user ON notifications USING btree (user_id, id DESC);
CREATE INDEX notifications_created ON notifications USING btree (created_at);
CREATE INDEX notifications_unread ON notifications USING btree (user_id) WHERE (read_at IS NULL);
-- Os avisos não lidos de uma página, para marcar os que deixaram de valer.
CREATE INDEX notifications_unread_path ON notifications USING btree (((notice ->> 'path'::text))) WHERE (read_at IS NULL);

CREATE OR REPLACE FUNCTION notification_notice_valid(notice jsonb)
 RETURNS boolean
 LANGUAGE sql
 IMMUTABLE
AS $function$
    select coalesce(
        jsonb_typeof(notice) = 'object'
        and jsonb_typeof(notice -> 'code') = 'string'
        and jsonb_typeof(notice -> 'params') = 'object'
        and jsonb_typeof(notice -> 'path') = 'string'
        and notice ->> 'path' like '/%',
        false)
$function$;
