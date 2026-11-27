-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table feedback_upload_counts (
    user_id bigint not null,
    hour timestamp with time zone not null,
    uploads integer not null,
    constraint feedback_upload_counts_pkey PRIMARY KEY (user_id, hour),
    constraint feedback_upload_counts_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    constraint feedback_upload_counts_hour_check CHECK (date_trunc('hour'::text, hour, 'UTC'::text) = hour),
    constraint feedback_upload_counts_uploads_check CHECK (uploads >= 1)
);
