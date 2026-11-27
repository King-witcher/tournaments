-- Administração do site (27/11): o superadmin, ligado só por SQL, e o
-- feedback que quem entrou manda pelo cabeçalho, com até 3 imagens no bucket
-- privado (o dos screenshots). Como nos screenshots, o navegador manda cada
-- imagem direto ao bucket por uma URL assinada: o upload pedido fica pendente
-- (feedback_id nulo) até o envio do feedback, e toda imagem apagada, por
-- qualquer caminho, deixa o nome na fila feedback_image_deletions, que a
-- rotina diária esvazia. Decisões em docs/decisions/admin.md.

-- 1. Superadmin: vê a área /admin. Nenhuma rota muda esta coluna.
alter table users add column is_superadmin boolean not null default false;
comment on column users.is_superadmin is
    'Vê a área de administração do site (/admin). Só muda por SQL manual.';

-- 2. O feedback.
create table feedback (
    id              bigint generated always as identity primary key,
    -- Quem mandou. Nulo: a conta foi excluída (anonimizada ou apagada).
    author_id       bigint references users (id) on delete set null,
    -- Até o MAX_MESSAGE da API; sem espaços nas pontas.
    message         text not null
                    check (length(message) between 1 and 5000 and message = btrim(message)),
    status          text not null default 'new' check (status in ('new', 'seen', 'archived')),
    -- O contexto de quando foi mandado: a página (sem o idioma e sem o token
    -- da sala de veto), o idioma, o navegador, a janela e o tema.
    page_path       text not null
                    check (starts_with(page_path, '/') and length(page_path) <= 500),
    locale          text not null check (locale in ('pt', 'es', 'en')),
    user_agent      text not null check (length(user_agent) <= 500),
    viewport_width  integer check (viewport_width between 1 and 100000),
    viewport_height integer check (viewport_height between 1 and 100000),
    theme           text not null check (theme in ('light', 'dark')),
    -- A comunidade e o torneio da página, se ela era de um. Nulo também
    -- depois que eles são apagados: o caminho continua.
    tenant_id       bigint references tenants (id) on delete set null,
    tournament_id   bigint references tournaments (id) on delete set null,
    -- Nota interna de quem trata. Nulo: sem nota.
    note            text check (note <> '' and length(note) <= 5000),
    -- Quem assumiu o tratamento. Nulo: ninguém.
    assignee_id     bigint references users (id) on delete set null,
    created_at      timestamptz not null default now()
);

create index feedback_status_idx on feedback (status, created_at desc, id desc);
create index feedback_created_idx on feedback (created_at desc, id desc);
create index feedback_author_idx on feedback (author_id) where author_id is not null;

-- 3. As imagens: pendentes (feedback_id nulo, só de quem pediu) ou do
-- feedback, na posição 1 a 3.
create table feedback_images (
    id                bigint generated always as identity primary key,
    -- Nulo: o upload foi pedido e o feedback ainda não foi mandado.
    feedback_id       bigint references feedback (id) on delete cascade,
    -- Quem pediu o upload, o único que o usa num feedback. Nulo: a conta foi
    -- apagada.
    uploaded_by       bigint references users (id) on delete set null,
    object_key        text not null unique
                      check (object_key ~ '^feedback/[1-9A-HJ-NP-Za-km-z]{22}\.(webp|jpg)$'),
    content_type      text not null check (content_type in ('image/webp', 'image/jpeg')),
    -- Bytes, até o MAX_BYTES da API.
    size              integer not null check (size between 1 and 2097152),
    -- A ordem no feedback; nula enquanto pendente.
    position          smallint check (position between 1 and 3),
    -- Até quando a URL de upload vale.
    upload_expires_at timestamptz not null,
    created_at        timestamptz not null default now(),
    constraint feedback_images_position check ((feedback_id is null) = (position is null)),
    constraint feedback_images_upload_expires check (upload_expires_at > created_at),
    constraint feedback_images_one_per_position unique (feedback_id, position)
);

create index feedback_images_pending_idx on feedback_images (created_at)
    where feedback_id is null;
create index feedback_images_uploaded_by_idx on feedback_images (uploaded_by)
    where uploaded_by is not null;

-- O objeto e o tamanho não mudam, e a imagem de um feedback não passa a
-- outro (nem volta a pendente). Passa o set null de uploaded_by (a conta
-- apagada), comparando em jsonb sem a coluna.
create function feedback_images_guard() returns trigger
language plpgsql as $$
begin
    if to_jsonb(new) - 'uploaded_by' - 'feedback_id' - 'position'
       is distinct from to_jsonb(old) - 'uploaded_by' - 'feedback_id' - 'position'
       or (old.feedback_id is not null
           and (new.feedback_id, new.position) is distinct from (old.feedback_id, old.position))
       or new.uploaded_by is distinct from old.uploaded_by and new.uploaded_by is not null
    then
        raise exception 'imagem de feedback % não muda', old.id
            using errcode = 'check_violation', constraint = 'feedback_images_immutable';
    end if;
    return new;
end $$;

create trigger feedback_images_guard
    before update on feedback_images
    for each row execute function feedback_images_guard();

-- 4. A fila do que sai do bucket, a última passada da rotina e a contagem de
-- uploads por pessoa e hora.
create table feedback_image_deletions (
    object_key        text primary key
                      check (object_key ~ '^feedback/[1-9A-HJ-NP-Za-km-z]{22}\.(webp|jpg)$'),
    -- Antes disso, a rotina não apaga o objeto (o mesmo PUT o gravaria de novo).
    upload_expires_at timestamptz not null,
    queued_at         timestamptz not null default now()
);

create table feedback_sweeps (
    singleton boolean primary key default true check (singleton),
    swept_at  timestamptz not null
);

create table feedback_upload_counts (
    user_id bigint not null references users (id) on delete cascade,
    -- O começo da hora, em UTC.
    hour    timestamptz not null check (date_trunc('hour', hour, 'UTC') = hour),
    uploads integer not null check (uploads >= 1),
    primary key (user_id, hour)
);

-- Toda imagem apagada, por qualquer caminho (o feedback excluído, o upload
-- abandonado), deixa o nome na fila.
create function feedback_images_deleted() returns trigger
language plpgsql as $$
begin
    insert into feedback_image_deletions (object_key, upload_expires_at)
    values (old.object_key, old.upload_expires_at)
    on conflict (object_key) do nothing;
    return null;
end $$;

create trigger feedback_images_deleted
    after delete on feedback_images
    for each row execute function feedback_images_deleted();

-- 5. Conta excluída (anonimizada): o feedback fica, sem o autor; os uploads
-- pendentes dela saem (os objetos vão para a fila) e ela deixa de tratar
-- feedback.
create function users_deleted_feedback() returns trigger
language plpgsql as $$
begin
    update feedback set author_id = null where author_id = new.id;
    update feedback set assignee_id = null where assignee_id = new.id;
    delete from feedback_images where uploaded_by = new.id and feedback_id is null;
    update feedback_images set uploaded_by = null where uploaded_by = new.id;
    return null;
end $$;

create trigger users_deleted_feedback
    after update of deleted_at on users
    for each row when (old.deleted_at is null and new.deleted_at is not null)
    execute function users_deleted_feedback();
