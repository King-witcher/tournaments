-- Rastro depois da exclusão de conta (docs/decisions/deletion.md, "Rastro
-- depois da exclusão"). Do usuário, 28/11: quem manda algo criminoso e exclui
-- a conta continua rastreável. Fica um registro selado, que só a
-- administração do site lê (por SQL; nenhuma rota o devolve), por 1 ano, com
-- só o rastro: os arquivos continuam saindo do bucket como antes.
--
-- 1. deleted_accounts: quem a conta era, gravado pela exclusão antes de
--    anonimizar, na mesma transação. Sem chave estrangeira para users: o
--    registro sobrevive até a um delete da linha.
-- 2. upload_records: quem enviou cada arquivo registrado (de todo tipo),
--    quando e de onde (IP e navegador do pedido que registra). O upload
--    pedido e nunca registrado não entra. released_at é quando o objeto entrou
--    numa fila de exclusão (por trigger nas quatro filas); a retenção conta 1
--    ano a partir daí.
-- 3. legal_holds: retenção legal (pedido de autoridade, denúncia), gravada por
--    SQL pelo superadmin. Com uma vigente, a rotina diária não apaga o
--    registro selado, os uploads nem os eventos de auditoria da pessoa.
-- 4. O IP e o navegador dos eventos de auditoria da conta excluída ficam: o
--    trigger users_deleted_audit, que os zerava, sai. A retenção do registro
--    de auditoria continua 1 ano do evento.
--
-- Sem dados para corrigir: as tabelas nascem vazias, e os uploads de antes
-- não ganham registro (o IP não foi guardado).

-- 1. Conta excluída.
create table deleted_accounts (
    -- O id da conta (users.id), sem chave estrangeira.
    user_id            bigint primary key,
    email              text,
    display_name       text not null,
    -- A foto enviada (avatars/...) e o avatar do Discord, de antes da exclusão.
    avatar_key         text,
    avatar_url         text,
    -- [{provider, provider_user_id, linked_at}]: os logins pelo Discord e pelo Google.
    identities         jsonb not null,
    had_password       boolean not null,
    -- [{tenant_id, tenant_slug, tenant_name, nickname, role, joined_at, left_at}]: todas as comunidades, também as que já tinha deixado.
    nicknames          jsonb not null,
    account_created_at timestamptz not null,
    deleted_at         timestamptz not null default now(),
    keep_until         timestamptz not null,
    constraint deleted_accounts_identities check (jsonb_typeof(identities) = 'array'),
    constraint deleted_accounts_nicknames check (jsonb_typeof(nicknames) = 'array'),
    constraint deleted_accounts_keep_until check (keep_until > deleted_at)
);

comment on table deleted_accounts is
    'Registro selado da conta excluída: quem ela era, por 1 ano (keep_until), só para a administração do site.';
comment on column deleted_accounts.user_id is 'O id da conta (users.id), sem chave estrangeira.';
comment on column deleted_accounts.avatar_key is 'A foto enviada, de antes da exclusão (o arquivo sai do bucket).';
comment on column deleted_accounts.avatar_url is 'O avatar do Discord, de antes da exclusão.';
comment on column deleted_accounts.identities is
    '[{provider, provider_user_id, linked_at}]: os logins pelo Discord e pelo Google.';
comment on column deleted_accounts.nicknames is
    '[{tenant_id, tenant_slug, tenant_name, nickname, role, joined_at, left_at}]: todas as comunidades, também as que já tinha deixado.';
comment on constraint deleted_accounts_identities on deleted_accounts is 'identities é uma lista.';
comment on constraint deleted_accounts_nicknames on deleted_accounts is 'nicknames é uma lista.';
comment on constraint deleted_accounts_keep_until on deleted_accounts is 'Guardado até depois da exclusão.';

-- 2. Uploads registrados.
create table upload_records (
    id               bigint generated always as identity primary key,
    -- Quem enviou (users.id), sem chave estrangeira.
    user_id          bigint not null,
    kind             text not null constraint upload_records_kind check (kind in (
                         'avatar', 'logo', 'tenant_cover', 'tournament_cover', 'rules',
                         'screenshot', 'ticket', 'feedback')),
    object_key       text not null constraint upload_records_object_key_key unique,
    content_type     text not null
                     constraint upload_records_content_type check (content_type in ('image/webp', 'image/jpeg')),
    size             integer not null constraint upload_records_size check (size between 1 and 2097152),
    ip               inet,
    user_agent       text constraint upload_records_user_agent
                     check (char_length(user_agent) between 1 and 256),
    -- A comunidade e o torneio (ids sem chave estrangeira e o endereço de quando foi enviado).
    tenant_id        bigint,
    tenant_slug      text,
    tournament_id    bigint,
    tournament_slug  text,
    created_at       timestamptz not null default now(),
    released_at      timestamptz,
    constraint upload_records_tenant_labeled check ((tenant_id is null) = (tenant_slug is null)),
    constraint upload_records_tournament_labeled
        check ((tournament_id is null) = (tournament_slug is null)),
    constraint upload_records_tournament_in_tenant check (tournament_id is null or tenant_id is not null),
    constraint upload_records_scope check (case kind
        when 'avatar' then tenant_id is null
        when 'logo' then tenant_id is not null and tournament_id is null
        when 'tenant_cover' then tenant_id is not null and tournament_id is null
        when 'feedback' then true
        else tournament_id is not null end)
);

create index upload_records_user_idx on upload_records (user_id, created_at desc);
create index upload_records_released_idx on upload_records (released_at) where released_at is not null;

comment on table upload_records is
    'Quem enviou cada arquivo registrado, quando e de onde; sai 1 ano depois de o arquivo deixar de ser usado (released_at).';
comment on column upload_records.user_id is 'Quem enviou (users.id), sem chave estrangeira.';
comment on column upload_records.ip is 'O IP do pedido que registrou o upload; nulo: sem IP (local, testes).';
comment on column upload_records.tenant_id is
    'A comunidade (sem chave estrangeira); tenant_slug, o endereço de quando foi enviado. No feedback, a da página.';
comment on column upload_records.released_at is
    'Quando o objeto entrou numa fila de exclusão do bucket; nulo: o arquivo ainda é usado.';
comment on constraint upload_records_kind on upload_records is 'O tipo de upload, de todo o site.';
comment on constraint upload_records_content_type on upload_records is 'Só WebP e JPEG, como os uploads.';
comment on constraint upload_records_size on upload_records is 'O maior dos limites de upload (2 MB).';
comment on constraint upload_records_user_agent on upload_records is 'O navegador, cortado como o da sessão.';
comment on constraint upload_records_tenant_labeled on upload_records is 'A comunidade tem o endereço junto.';
comment on constraint upload_records_tournament_labeled on upload_records is 'O torneio tem o endereço junto.';
comment on constraint upload_records_tournament_in_tenant on upload_records is 'Torneio só com a comunidade.';
comment on constraint upload_records_scope on upload_records is
    'A foto não tem comunidade; logo e capa da comunidade, sem torneio; o resto, menos o feedback, com torneio.';

-- 3. Retenção legal.
create table legal_holds (
    id          bigint generated always as identity primary key,
    -- A pessoa (users.id), sem chave estrangeira: vale também para a conta excluída.
    user_id     bigint not null,
    held_until  timestamptz not null,
    reason      text not null constraint legal_holds_reason check (char_length(reason) between 1 and 2000),
    created_at  timestamptz not null default now(),
    constraint legal_holds_held_until check (held_until > created_at)
);

create index legal_holds_user_idx on legal_holds (user_id, held_until);

comment on table legal_holds is
    'Retenção legal, gravada por SQL pelo superadmin: até held_until, a rotina não apaga o rastro da pessoa.';
comment on column legal_holds.user_id is 'A pessoa (users.id), sem chave estrangeira: vale também para a conta excluída.';
comment on constraint legal_holds_reason on legal_holds is 'O motivo (o pedido, a denúncia), de 1 a 2000 caracteres.';
comment on constraint legal_holds_held_until on legal_holds is 'Termina depois de criada.';

-- Só de inserção: o registro selado nunca muda; o do upload, só para marcar a
-- saída uma vez.
create function deleted_accounts_immutable() returns trigger
language plpgsql as $$
begin
    raise exception 'registro da conta excluída % não muda', old.user_id
        using errcode = 'check_violation', constraint = 'deleted_accounts_immutable';
end $$;

create trigger deleted_accounts_immutable
    before update on deleted_accounts
    for each row execute function deleted_accounts_immutable();

comment on function deleted_accounts_immutable() is 'O registro da conta excluída não muda.';
comment on trigger deleted_accounts_immutable on deleted_accounts is 'O registro da conta excluída não muda.';

create function upload_records_immutable() returns trigger
language plpgsql as $$
begin
    if to_jsonb(new) - 'released_at' <> to_jsonb(old) - 'released_at'
       or (old.released_at is not null and new.released_at is distinct from old.released_at)
       or new.released_at is null
    then
        raise exception 'registro do upload % não muda', old.id
            using errcode = 'check_violation', constraint = 'upload_records_immutable';
    end if;
    return new;
end $$;

create trigger upload_records_immutable
    before update on upload_records
    for each row execute function upload_records_immutable();

comment on function upload_records_immutable() is 'O registro do upload só ganha released_at, uma vez.';
comment on trigger upload_records_immutable on upload_records is 'O registro do upload só ganha released_at, uma vez.';

-- O objeto que entra numa fila de exclusão deixa de ser usado: a retenção do
-- registro começa a contar.
create function upload_released() returns trigger
language plpgsql as $$
begin
    update upload_records set released_at = now()
    where object_key = new.object_key and released_at is null;
    return null;
end $$;

comment on function upload_released() is 'Marca released_at no registro do objeto que entrou na fila de exclusão.';

create trigger image_deletions_released after insert on image_deletions
    for each row execute function upload_released();
create trigger screenshot_deletions_released after insert on screenshot_deletions
    for each row execute function upload_released();
create trigger ticket_image_deletions_released after insert on ticket_image_deletions
    for each row execute function upload_released();
create trigger feedback_image_deletions_released after insert on feedback_image_deletions
    for each row execute function upload_released();

comment on trigger image_deletions_released on image_deletions is 'O registro do upload ganha released_at.';
comment on trigger screenshot_deletions_released on screenshot_deletions is 'O registro do upload ganha released_at.';
comment on trigger ticket_image_deletions_released on ticket_image_deletions is 'O registro do upload ganha released_at.';
comment on trigger feedback_image_deletions_released on feedback_image_deletions is 'O registro do upload ganha released_at.';

-- 4. O IP e o navegador dos eventos da conta excluída ficam.
drop trigger users_deleted_audit on users;
drop function users_deleted_audit();

comment on column audit_events.ip is
    'De onde veio o pedido: só nos eventos de conta. Fica na conta excluída (o rastro), até a retenção de 1 ano.';
