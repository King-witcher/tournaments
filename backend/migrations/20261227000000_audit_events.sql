-- Registro de auditoria (docs/decisions/audit.md): quem fez o quê na
-- plataforma inteira (conta, comunidade, torneio, administração), numa
-- tabela só. Cada evento é gravado pela API na mesma transação da ação; só
-- mudanças, nunca leituras. Quem vê é decidido pelo domínio do código
-- (`domínio.ação`): `account.*` a própria pessoa (o alvo) e o superadmin,
-- `feedback.*` e `scanner.*` só o superadmin, o resto (o escopo de uma
-- comunidade) a organização dela e o superadmin.
--
-- Sem chave estrangeira para a comunidade nem para o torneio: o registro
-- sobrevive à exclusão deles (os nomes do momento ficam nos *_label). O nome
-- de uma pessoa nunca é copiado: a API o lê na hora, e a conta excluída
-- aparece como excluída.
--
-- Dados existentes: tabela nova, nada a corrigir.

-- 1. O que mudou: `{ "<campo>": { "from": <valor>, "to": <valor> } }`, ou
-- `{ "<campo>": {} }` para "mudou" sem os valores (texto longo, imagem).
-- Falso (nunca erro) para qualquer entrada.
create function audit_changes_valid(changes jsonb) returns boolean
language sql immutable as $$
    select case when jsonb_typeof(changes) = 'object' then not exists (
        select 1 from jsonb_each(changes) as c
        where case when jsonb_typeof(c.value) = 'object'
                   then not (c.value = '{}'::jsonb
                             or (c.value ?& array['from', 'to']
                                 and (select count(*) from jsonb_object_keys(c.value)) = 2))
                   else true end)
    else false end
$$;

-- 2. O evento.
create table audit_events (
    id               bigint generated always as identity primary key,
    -- O catálogo inteiro (o `Action` da API): ação nova pede migration.
    action           text not null
                     constraint audit_events_action check (action in (
        'account.created', 'account.signed_in', 'account.sign_in_failed',
        'account.session_revoked', 'account.password_set', 'account.password_changed',
        'account.password_removed', 'account.email_changed', 'account.identity_linked',
        'account.identity_unlinked', 'account.profile_changed',
        'account.deletion_scheduled', 'account.deletion_cancelled', 'account.deleted',
        'tenant.created', 'tenant.settings_changed', 'tenant.ownership_transferred',
        'tenant.deletion_scheduled', 'tenant.deletion_cancelled', 'tenant.deleted',
        'member.joined', 'member.left', 'member.removed', 'member.role_changed',
        'member.nickname_changed',
        'invite.rotated',
        'discord.webhook_changed',
        'rating.settings_changed', 'rating.adjusted',
        'tournament.created', 'tournament.settings_changed', 'tournament.translation_changed',
        'tournament.published', 'tournament.unpublished', 'tournament.check_in_opened',
        'tournament.check_in_closed', 'tournament.started', 'tournament.start_undone',
        'tournament.deleted',
        'stage.check_in_opened', 'stage.started', 'stage.start_undone', 'stage.tie_decided',
        'team.drawn', 'team.formation_changed', 'team.roster_changed', 'team.substituted',
        'team.seeding_changed', 'team.withdrew',
        'participant.registered', 'participant.unregistered', 'participant.added',
        'participant.removed', 'participant.checked_in', 'participant.check_in_undone',
        'participant.withdrew',
        'match.game_entered', 'match.game_corrected', 'match.game_replayed',
        'match.result_set', 'match.veto_undone', 'match.screenshot_removed',
        'feedback.deleted',
        'scanner.unbanned')),
    -- 'user': uma pessoa agiu; 'system': o agendador.
    origin           text not null
                     constraint audit_events_origin check (origin in ('user', 'system')),
    -- Quem agiu. Nulo com origin 'system', e também com 'user' quando não se
    -- sabe quem foi (a falha ao entrar, em nome de uma conta) ou a linha do
    -- usuário foi apagada (nunca acontece: a conta é anonimizada).
    actor_id         bigint references users (id) on delete set null,
    -- O escopo: a comunidade e o torneio, sem chave estrangeira, com o nome
    -- do momento. Nulos fora de uma comunidade (conta, administração).
    tenant_id        bigint,
    tenant_label     text constraint audit_events_tenant_label
                     check (char_length(tenant_label) between 1 and 200),
    tournament_id    bigint,
    tournament_label text constraint audit_events_tournament_label
                     check (char_length(tournament_label) between 1 and 200),
    -- Sobre o que foi a ação. Nulo: a ação não tem alvo além do escopo.
    -- O id é nulo quando o alvo não é linha de tabela (a série, pela chave;
    -- o IP de um scanner, no label).
    target_type      text constraint audit_events_target_type check (target_type in (
        'user', 'tenant', 'tournament', 'stage', 'match', 'game', 'team', 'feedback',
        'scanner')),
    target_id        bigint,
    -- O nome do alvo no momento; nunca o nome de uma pessoa (lido na hora).
    target_label     text constraint audit_events_target_label
                     check (char_length(target_label) between 1 and 200),
    -- O que a ação precisa além do alvo (método de login, provedor, idioma...).
    details          jsonb not null default '{}'
                     constraint audit_events_details check (jsonb_typeof(details) = 'object'),
    -- Só os campos que mudaram (audit_changes_valid).
    changes          jsonb not null default '{}'
                     constraint audit_events_changes check (audit_changes_valid(changes)),
    -- De onde veio o pedido: só nos eventos de conta. Nulos ao anonimizar a
    -- conta (users_deleted_audit).
    ip               inet,
    user_agent       text constraint audit_events_user_agent
                     check (char_length(user_agent) between 1 and 256),
    created_at       timestamptz not null default now(),
    -- O agendador não tem pessoa.
    constraint audit_events_system_actor check (origin = 'user' or actor_id is null),
    -- Conta, feedback e scanner nunca são de uma comunidade; o resto sempre é.
    constraint audit_events_scope check (
        (tenant_id is null) = (split_part(action, '.', 1) in ('account', 'feedback', 'scanner'))),
    constraint audit_events_tournament_in_tenant check (tournament_id is null or tenant_id is not null),
    constraint audit_events_tenant_labeled check ((tenant_id is null) = (tenant_label is null)),
    constraint audit_events_tournament_labeled
        check ((tournament_id is null) = (tournament_label is null)),
    constraint audit_events_target check (
        target_type is not null or (target_id is null and target_label is null)),
    -- A pessoa: pelo id, sem nome copiado.
    constraint audit_events_target_user check (
        target_type is distinct from 'user' or (target_id is not null and target_label is null)),
    -- O evento de conta é sempre sobre a própria conta.
    constraint audit_events_account_target check (
        not starts_with(action, 'account.') or target_type = 'user'),
    constraint audit_events_request check (
        starts_with(action, 'account.') or (ip is null and user_agent is null))
);

comment on table audit_events is
    'Registro de auditoria: quem fez o quê. Gravado na transação da ação; retenção de 1 ano.';

-- As leituras, sempre da mais nova (created_at desc, id desc, o cursor): a
-- da comunidade, a de um torneio, a de uma pessoa (quem agiu ou o alvo; a
-- atividade da conta é o alvo com `account.*`, e o anonimizar usa o mesmo
-- índice) e a do superadmin, que também serve à retenção.
create index audit_events_tenant_idx on audit_events (tenant_id, created_at desc, id desc)
    where tenant_id is not null;
create index audit_events_tournament_idx
    on audit_events (tournament_id, created_at desc, id desc)
    where tournament_id is not null;
create index audit_events_actor_idx on audit_events (actor_id, created_at desc, id desc)
    where actor_id is not null;
create index audit_events_target_user_idx
    on audit_events (target_id, created_at desc, id desc)
    where target_type = 'user';
create index audit_events_created_idx on audit_events (created_at desc, id desc);

-- 3. A última passada da retenção (uma por dia).
create table audit_sweeps (
    singleton boolean primary key default true check (singleton),
    swept_at  timestamptz not null
);

-- 4. Conta excluída (anonimizada): os eventos ficam, sem o IP e o navegador.
create function users_deleted_audit() returns trigger
language plpgsql as $$
begin
    update audit_events set ip = null, user_agent = null
    where target_type = 'user' and target_id = new.id
      and (ip is not null or user_agent is not null);
    return null;
end $$;

create trigger users_deleted_audit
    after update of deleted_at on users
    for each row when (old.deleted_at is null and new.deleted_at is not null)
    execute function users_deleted_audit();
