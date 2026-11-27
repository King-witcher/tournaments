-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table screenshot_upload_counts (
    user_id bigint not null,
    hour timestamp with time zone not null,
    uploads integer not null,
    constraint screenshot_upload_counts_pkey PRIMARY KEY (user_id, hour),
    constraint screenshot_upload_counts_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    constraint screenshot_upload_counts_hour_check CHECK (hour = date_trunc('hour'::text, hour, 'UTC'::text)),
    constraint screenshot_upload_counts_uploads_check CHECK (uploads > 0)
);
