-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table push_subscriptions (
    id bigint generated always as identity not null,
    user_id bigint not null,
    endpoint text not null,
    p256dh text not null,
    auth text not null,
    locale text not null,
    created_at timestamp with time zone default now() not null,
    last_used_at timestamp with time zone,
    constraint push_subscriptions_pkey PRIMARY KEY (id),
    constraint push_subscriptions_endpoint_key UNIQUE (endpoint),
    constraint push_subscriptions_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    constraint push_subscriptions_auth_format CHECK (auth ~ '^[A-Za-z0-9_-]{22}$'::text),
    constraint push_subscriptions_endpoint_format CHECK (endpoint ~ '^https://[!-~]+$'::text AND length(endpoint) <= 2048),
    constraint push_subscriptions_locale_check CHECK (locale = ANY (ARRAY['pt'::text, 'es'::text, 'en'::text])),
    constraint push_subscriptions_p256dh_format CHECK (p256dh ~ '^[A-Za-z0-9_-]{87}$'::text)
);

CREATE INDEX push_subscriptions_user_id_idx ON push_subscriptions USING btree (user_id);

CREATE TRIGGER push_subscriptions_user_deleted BEFORE INSERT OR UPDATE ON push_subscriptions FOR EACH ROW EXECUTE FUNCTION refuse_deleted_user('push_subscriptions_user_deleted');
