-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table ticket_image_deletions (
    object_key text not null,
    queued_at timestamp with time zone default now() not null,
    upload_expires_at timestamp with time zone not null,
    constraint ticket_image_deletions_pkey PRIMARY KEY (object_key),
    constraint ticket_image_deletions_object_key_check CHECK (object_key ~ ('^tickets/[a-z0-9]+(-[a-z0-9]+)*/[a-z0-9]+(-[a-z0-9]+)*/'::text || '[1-9A-HJ-NP-Za-km-z]{22}\.(webp|jpg)$'::text))
);
