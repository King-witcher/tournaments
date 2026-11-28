-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table screenshot_deletions (
    object_key text not null,
    queued_at timestamp with time zone default now() not null,
    -- Até quando a URL de upload do objeto vale: antes disso, a rotina não o apaga do bucket.
    upload_expires_at timestamp with time zone not null,
    constraint screenshot_deletions_pkey PRIMARY KEY (object_key),
    constraint screenshot_deletions_object_key_check CHECK (object_key ~ (('^screenshots/[a-z0-9]+(-[a-z0-9]+)*/[a-z0-9]+(-[a-z0-9]+)*/'::text || '(wb|lb|gf|rr|sw|pl)-[1-9][0-9]*-[1-9][0-9]*/mapa-[1-9][0-9]*-'::text) || '[1-9A-HJ-NP-Za-km-z]{22}\.(webp|jpg)$'::text))
);

-- O registro do upload ganha released_at.
CREATE TRIGGER screenshot_deletions_released AFTER INSERT ON screenshot_deletions FOR EACH ROW EXECUTE FUNCTION upload_released();
