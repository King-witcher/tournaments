-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table user_identities (
    provider text not null,
    provider_user_id text not null,
    user_id bigint not null,
    created_at timestamp with time zone default now() not null,
    constraint user_identities_pkey PRIMARY KEY (provider, provider_user_id),
    constraint user_identities_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    constraint user_identities_google_sub_format CHECK (provider <> 'google'::text OR provider_user_id ~ '^[!-~]{1,255}$'::text),
    constraint user_identities_provider_check CHECK (provider = ANY (ARRAY['discord'::text, 'google'::text])),
    constraint user_identities_provider_user_id_check CHECK (provider_user_id <> ''::text)
);

CREATE UNIQUE INDEX user_identities_user_provider_idx ON user_identities USING btree (user_id, provider);

CREATE TRIGGER user_identities_user_deleted BEFORE INSERT OR UPDATE ON user_identities FOR EACH ROW EXECUTE FUNCTION refuse_deleted_user('user_identities_user_deleted');
