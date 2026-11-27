-- Chamados (docs/decisions/tickets.md): dentro de um torneio, quem joga fala
-- com a organização (denúncia, problema que impede jogar, pedido de saída),
-- sem tipos: título, a conversa e imagens. O identificador público é o
-- número do chamado no torneio (#12). Só o autor e a organização veem o
-- chamado; isso é regra da API, o banco guarda a forma e os estados.
--
-- As imagens ficam no bucket privado, como os screenshots: aqui só o nome do
-- objeto, e toda imagem apagada, por qualquer caminho (o torneio ou a
-- comunidade excluídos, o upload nunca enviado com uma mensagem), deixa o
-- nome em ticket_image_deletions, que a rotina diária da API esvazia
-- apagando do bucket.
--
-- Dados existentes: tabelas novas, nada a corrigir.

-- 1. O chamado. A série é opcional (aberto pelo "Relatar problema" dela) e
-- não tem chave estrangeira: série não é linha de tabela (a chave é refeita
-- da configuração e do histórico), e a fase pode sair do torneio depois de
-- desfazer o início. A API confere que ela existe ao abrir.
create table tickets (
    id            bigint generated always as identity primary key,
    tenant_id     bigint not null,
    tournament_id bigint not null,
    -- O número no torneio, a partir de 1 (ticket_numbers).
    number        integer not null check (number >= 1),
    -- Uma linha, sem espaços nas pontas; até 120 (a constante da API).
    title         text not null
                  constraint tickets_title
                  check (char_length(title) between 1 and 120 and title = btrim(title)),
    -- Quem abriu; nulo se a conta foi excluída.
    author_id     bigint,
    status        text not null default 'open' check (status in ('open', 'closed')),
    -- A série: posição da fase e a partida no banco (wb-1-3), as duas ou
    -- nenhuma.
    match_stage   smallint,
    match_key     text check (match_key ~ '^(wb|lb|gf|rr|sw|pl)-[1-9][0-9]*-[1-9][0-9]*$'),
    -- Quem da organização assumiu; nulo enquanto ninguém (ou depois de
    -- liberar, ou com a conta excluída).
    assignee_id   bigint,
    -- Quando assumiu; nulo sem ninguém (fica com a conta excluída).
    assigned_at   timestamptz,
    -- Quem fechou e quando; nulos com o chamado aberto (quem, também com a
    -- conta excluída).
    closed_by     bigint,
    closed_at     timestamptz,
    created_at    timestamptz not null default now(),
    unique (tenant_id, id),
    unique (tournament_id, number),
    foreign key (tenant_id, tournament_id) references tournaments (tenant_id, id)
        on delete cascade,
    foreign key (tenant_id, author_id) references tenant_members (tenant_id, user_id)
        on delete set null (author_id),
    foreign key (tenant_id, assignee_id) references tenant_members (tenant_id, user_id)
        on delete set null (assignee_id),
    foreign key (tenant_id, closed_by) references tenant_members (tenant_id, user_id)
        on delete set null (closed_by),
    constraint tickets_match
        check ((match_stage is null) = (match_key is null) and match_stage >= 1),
    constraint tickets_assigned check (assignee_id is null or assigned_at is not null),
    constraint tickets_closed check (
        (status = 'closed') = (closed_at is not null)
        and (closed_at is not null or closed_by is null))
);

create index tickets_author_idx on tickets (tenant_id, author_id) where author_id is not null;
create index tickets_open_idx on tickets (tournament_id) where status = 'open';

-- O último número de cada torneio: abrir um chamado soma um aqui, e a linha
-- travada até o commit põe os chamados simultâneos em fila.
create table ticket_numbers (
    tenant_id     bigint not null,
    tournament_id bigint primary key,
    last_number   integer not null check (last_number >= 1),
    foreign key (tenant_id, tournament_id) references tournaments (tenant_id, id)
        on delete cascade
);

-- O chamado não muda de torneio, número, título, autor nem série (o autor só
-- some com a conta, pela própria chave estrangeira); quem assume é da
-- organização ativa.
create function tickets_guard() returns trigger
language plpgsql as $$
declare
    mutable text[] := array['status', 'assignee_id', 'assigned_at', 'closed_by', 'closed_at',
                            'author_id'];
begin
    if tg_op = 'UPDATE' and (
        to_jsonb(new) - mutable <> to_jsonb(old) - mutable
        or (new.author_id is distinct from old.author_id and new.author_id is not null))
    then
        raise exception 'chamado % só muda de estado e de quem assumiu', old.id
            using errcode = 'check_violation', constraint = 'tickets_immutable';
    end if;
    if new.assignee_id is not null
       and new.assignee_id is distinct from (case when tg_op = 'UPDATE' then old.assignee_id end)
       and not exists (select 1 from tenant_members
                       where tenant_id = new.tenant_id and user_id = new.assignee_id
                         and left_at is null and role in ('organizer', 'owner'))
    then
        raise exception 'quem assume o chamado % não é da organização', new.number
            using errcode = 'check_violation', constraint = 'tickets_assignee_staff';
    end if;
    return new;
end $$;

create trigger tickets_guard
    before insert or update on tickets
    for each row execute function tickets_guard();

-- 2. A conversa: a descrição é a primeira mensagem. `by_author` diz se quem
-- escreveu é quem abriu (com a conta excluída, `author_id` some e isso fica).
create table ticket_messages (
    id         bigint generated always as identity primary key,
    tenant_id  bigint not null,
    ticket_id  bigint not null,
    -- Quem escreveu; nulo se a conta foi excluída.
    author_id  bigint,
    by_author  boolean not null,
    -- Várias linhas, sem espaços nas pontas; até 4000 (a constante da API).
    body       text not null
               constraint ticket_messages_body
               check (char_length(body) between 1 and 4000 and body = btrim(body)),
    created_at timestamptz not null default now(),
    unique (tenant_id, id),
    foreign key (tenant_id, ticket_id) references tickets (tenant_id, id) on delete cascade,
    foreign key (tenant_id, author_id) references tenant_members (tenant_id, user_id)
        on delete set null (author_id)
);

create index ticket_messages_ticket_idx on ticket_messages (ticket_id, id);
-- O limite de mensagens por hora de cada pessoa.
create index ticket_messages_author_idx on ticket_messages (author_id, created_at)
    where author_id is not null;

-- Mensagem só em chamado aberto, com `by_author` certo, e não muda (o autor
-- só some com a conta).
create function ticket_messages_guard() returns trigger
language plpgsql as $$
declare
    ticket tickets;
begin
    if tg_op = 'UPDATE' then
        if old.author_id is not null and new.author_id is null
           and to_jsonb(new) - 'author_id' = to_jsonb(old) - 'author_id' then
            return new;
        end if;
        raise exception 'mensagem % não muda', old.id
            using errcode = 'check_violation', constraint = 'ticket_messages_immutable';
    end if;
    select * into ticket from tickets where id = new.ticket_id;
    if ticket.status <> 'open' then
        raise exception 'mensagem no chamado fechado %', ticket.number
            using errcode = 'check_violation', constraint = 'ticket_messages_open';
    end if;
    if new.by_author <> (new.author_id is not distinct from ticket.author_id) then
        raise exception 'mensagem % com o autor trocado', new.id
            using errcode = 'check_violation', constraint = 'ticket_messages_by_author';
    end if;
    return new;
end $$;

create trigger ticket_messages_guard
    before insert or update on ticket_messages
    for each row execute function ticket_messages_guard();

-- 3. As imagens das mensagens. A linha nasce quando a API entrega a URL de
-- upload (sem mensagem) e passa a valer quando vai com uma mensagem, que a
-- confere no bucket.
create table ticket_images (
    id                bigint generated always as identity primary key,
    tenant_id         bigint not null,
    tournament_id     bigint not null,
    -- A mensagem; nulo enquanto o upload não foi enviado com uma.
    message_id        bigint,
    -- tickets/<comunidade>/<torneio>/<aleatório>.<ext>, com os slugs de
    -- quando foi enviado e 128 bits aleatórios em base58.
    object_key        text not null unique
                      constraint ticket_images_object_key
                      check (object_key ~ ('^tickets/[a-z0-9]+(-[a-z0-9]+)*/[a-z0-9]+(-[a-z0-9]+)*/'
                                           || '[1-9A-HJ-NP-Za-km-z]{22}\.(webp|jpg)$')),
    content_type      text not null check (content_type in ('image/webp', 'image/jpeg')),
    -- Bytes; até 2 MB (a mesma constante da API).
    size              integer not null check (size between 1 and 2097152),
    -- Quem enviou; nulo se a conta foi excluída.
    uploaded_by       bigint,
    created_at        timestamptz not null default now(),
    -- Até quando a URL de upload vale.
    upload_expires_at timestamptz not null,
    -- Quando foi com a mensagem; nulo enquanto não foi.
    attached_at       timestamptz,
    foreign key (tenant_id, tournament_id) references tournaments (tenant_id, id)
        on delete cascade,
    foreign key (tenant_id, message_id) references ticket_messages (tenant_id, id)
        on delete cascade,
    foreign key (tenant_id, uploaded_by) references tenant_members (tenant_id, user_id)
        on delete set null (uploaded_by),
    constraint ticket_images_extension
        check ((content_type = 'image/webp') = (object_key like '%.webp')),
    constraint ticket_images_attached check ((message_id is null) = (attached_at is null)),
    constraint ticket_images_upload_expires check (upload_expires_at > created_at)
);

create index ticket_images_message_idx on ticket_images (message_id) where message_id is not null;
create index ticket_images_pending_idx on ticket_images (created_at) where message_id is null;
create index ticket_images_uploaded_by_idx on ticket_images (tenant_id, uploaded_by)
    where uploaded_by is not null;

-- A imagem fica na pasta do torneio, vai numa mensagem do mesmo torneio e de
-- quem a enviou, até 4 por mensagem (a constante da API), e depois não muda
-- (quem enviou só some com a conta).
create function ticket_images_guard() returns trigger
language plpgsql as $$
declare
    mutable text[] := array['message_id', 'attached_at', 'uploaded_by'];
begin
    if tg_op = 'INSERT' and not exists (
        select 1 from tournaments t join tenants te on te.id = t.tenant_id
        where t.id = new.tournament_id
          and starts_with(new.object_key, 'tickets/' || te.slug || '/' || t.slug || '/'))
    then
        raise exception 'imagem % fora da pasta do torneio %', new.object_key, new.tournament_id
            using errcode = 'check_violation', constraint = 'ticket_images_object_key';
    end if;
    if tg_op = 'UPDATE' and (
        to_jsonb(new) - mutable <> to_jsonb(old) - mutable
        or (old.message_id is not null
            and (new.message_id, new.attached_at) is distinct from (old.message_id, old.attached_at))
        or (new.uploaded_by is distinct from old.uploaded_by and new.uploaded_by is not null))
    then
        raise exception 'imagem % não muda de objeto nem de mensagem', old.id
            using errcode = 'check_violation', constraint = 'ticket_images_immutable';
    end if;
    if new.message_id is not null
       and (tg_op = 'INSERT' or old.message_id is null) then
        if not exists (
            select 1 from ticket_messages m join tickets k on k.id = m.ticket_id
            where m.id = new.message_id and k.tournament_id = new.tournament_id
              and m.author_id is not distinct from new.uploaded_by)
        then
            raise exception 'imagem % numa mensagem de outro torneio ou de outra pessoa', new.id
                using errcode = 'check_violation', constraint = 'ticket_images_message';
        end if;
        if (select count(*) from ticket_images
            where message_id = new.message_id and id <> new.id) >= 4
        then
            raise exception 'mais de 4 imagens na mensagem %', new.message_id
                using errcode = 'check_violation', constraint = 'ticket_images_limit';
        end if;
    end if;
    return new;
end $$;

create trigger ticket_images_guard
    before insert or update on ticket_images
    for each row execute function ticket_images_guard();

-- 4. A fila do que sai do bucket: o nome de toda imagem apagada, por qualquer
-- caminho (inclusive a cascata do torneio e do tenant), com a validade da URL
-- de upload: antes disso, a rotina não apaga do bucket (o mesmo PUT gravaria
-- de novo, fora do banco e da fila).
create table ticket_image_deletions (
    object_key        text primary key
                      check (object_key ~ ('^tickets/[a-z0-9]+(-[a-z0-9]+)*/[a-z0-9]+(-[a-z0-9]+)*/'
                                           || '[1-9A-HJ-NP-Za-km-z]{22}\.(webp|jpg)$')),
    queued_at         timestamptz not null default now(),
    upload_expires_at timestamptz not null
);

create function ticket_images_deleted() returns trigger
language plpgsql as $$
begin
    insert into ticket_image_deletions (object_key, upload_expires_at)
    values (old.object_key, old.upload_expires_at)
    on conflict (object_key) do nothing;
    return null;
end $$;

create trigger ticket_images_deleted
    after delete on ticket_images
    for each row execute function ticket_images_deleted();

-- 5. A última passada da rotina diária (uma linha só).
create table ticket_image_sweeps (
    singleton boolean primary key default true check (singleton),
    swept_at  timestamptz not null
);

-- 6. Uploads pedidos por pessoa em cada hora, em todas as comunidades, como
-- os dos screenshots: cada URL entregue soma um, e nada desconta. A rotina
-- diária apaga as horas passadas.
create table ticket_upload_counts (
    -- Contagem da própria pessoa, que só existe com ela.
    user_id bigint not null references users (id) on delete cascade,
    -- O começo da hora, em UTC.
    hour    timestamptz not null check (hour = date_trunc('hour', hour, 'UTC')),
    uploads integer not null check (uploads > 0),
    primary key (user_id, hour)
);
