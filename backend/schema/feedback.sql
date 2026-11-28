-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table feedback (
    id bigint generated always as identity not null,
    author_id bigint,
    -- O texto, até o MAX_MESSAGE da API; sem espaços nas pontas. Nulo: só o título.
    message text,
    status text default 'new'::text not null,
    page_path text not null,
    locale text not null,
    user_agent text not null,
    viewport_width integer,
    viewport_height integer,
    theme text not null,
    tenant_id bigint,
    tournament_id bigint,
    note text,
    assignee_id bigint,
    created_at timestamp with time zone default now() not null,
    -- O título, até o MAX_TITLE da API; sem espaços nas pontas.
    title text not null,
    constraint feedback_pkey PRIMARY KEY (id),
    constraint feedback_assignee_id_fkey FOREIGN KEY (assignee_id) REFERENCES users(id) ON DELETE SET NULL,
    constraint feedback_author_id_fkey FOREIGN KEY (author_id) REFERENCES users(id) ON DELETE SET NULL,
    constraint feedback_tenant_id_fkey FOREIGN KEY (tenant_id) REFERENCES tenants(id) ON DELETE SET NULL,
    constraint feedback_tournament_id_fkey FOREIGN KEY (tournament_id) REFERENCES tournaments(id) ON DELETE SET NULL,
    constraint feedback_locale_check CHECK (locale = ANY (ARRAY['pt'::text, 'es'::text, 'en'::text])),
    -- A mensagem, quando há, tem de 1 a 5000 caracteres, sem espaços nas pontas.
    constraint feedback_message_check CHECK (message IS NULL OR length(message) >= 1 AND length(message) <= 5000 AND message = btrim(message)),
    constraint feedback_note_check CHECK (note <> ''::text AND length(note) <= 5000),
    constraint feedback_page_path_check CHECK (starts_with(page_path, '/'::text) AND length(page_path) <= 500),
    -- O estado do tratamento: novo, visto, resolvido ou arquivado.
    constraint feedback_status_check CHECK (status = ANY (ARRAY['new'::text, 'seen'::text, 'resolved'::text, 'archived'::text])),
    constraint feedback_theme_check CHECK (theme = ANY (ARRAY['light'::text, 'dark'::text])),
    -- O título tem de 1 a 120 caracteres, sem espaços nas pontas.
    constraint feedback_title_check CHECK (length(title) >= 1 AND length(title) <= 120 AND title = btrim(title)),
    constraint feedback_user_agent_check CHECK (length(user_agent) <= 500),
    constraint feedback_viewport_height_check CHECK (viewport_height >= 1 AND viewport_height <= 100000),
    constraint feedback_viewport_width_check CHECK (viewport_width >= 1 AND viewport_width <= 100000)
);

CREATE INDEX feedback_author_idx ON feedback USING btree (author_id) WHERE (author_id IS NOT NULL);
CREATE INDEX feedback_created_idx ON feedback USING btree (created_at DESC, id DESC);
CREATE INDEX feedback_status_idx ON feedback USING btree (status, created_at DESC, id DESC);
