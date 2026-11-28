-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table image_deletions (
    object_key text not null,
    upload_expires_at timestamp with time zone not null,
    queued_at timestamp with time zone default now() not null,
    constraint image_deletions_pkey PRIMARY KEY (object_key),
    constraint image_deletions_object_key_check CHECK (object_key ~ (('^(avatars|logos/[a-z0-9]+(-[a-z0-9]+)*|covers/[a-z0-9]+(-[a-z0-9]+)*(/[a-z0-9]+(-[a-z0-9]+)*)?'::text || '|rules/[a-z0-9]+(-[a-z0-9]+)*)/'::text) || '[1-9A-HJ-NP-Za-km-z]{22}\.(webp|jpg)$'::text))
);

-- O registro do upload ganha released_at.
CREATE TRIGGER image_deletions_released AFTER INSERT ON image_deletions FOR EACH ROW EXECUTE FUNCTION upload_released();
