-- Personificação pelo superadmin (`docs/decisions/admin.md`, "Ver como e
-- entrar como"): a sessão dele passa a valer como outra conta por até uma
-- hora, só para ver ou também para agir.
--
-- 1. `impersonator_id`: a ação feita durante a personificação grava quem
--    aparentava ser como quem agiu (`actor_id`) e o superadmin real aqui.
--    Sem chave para a exclusão apagar a autoria: `set null`, como `actor_id`.
-- 2. O domínio `admin` (início e fim da personificação), como `feedback` e
--    `scanner`, nunca é de uma comunidade.
--
-- Sem dados a corrigir: a coluna nasce nula, e os checks trocados só aceitam
-- mais do que antes.

alter table audit_events
    add column impersonator_id bigint references users (id) on delete set null,
    add constraint audit_events_impersonator check (
        impersonator_id is null or (actor_id is not null and impersonator_id <> actor_id));

comment on column audit_events.impersonator_id is
    'O superadmin que agia como quem agiu (actor_id), personificando a conta; nulo: a própria pessoa agiu.';
comment on constraint audit_events_impersonator on audit_events is
    'Quem personificava acompanha quem agiu e não é a mesma pessoa.';

create index audit_events_impersonator_idx on audit_events (impersonator_id, created_at desc, id desc)
    where impersonator_id is not null;

comment on index audit_events_impersonator_idx is
    'O que um superadmin fez como outras contas (o filtro de pessoa da administração).';

alter table audit_events drop constraint audit_events_scope;
alter table audit_events add constraint audit_events_scope check (
    (tenant_id is null) = (split_part(action, '.', 1) in ('account', 'admin', 'feedback', 'scanner')));

comment on constraint audit_events_scope on audit_events is
    'Conta, administração, feedback e scanner nunca são de uma comunidade; o resto sempre é.';

-- O check é trocado inteiro (o de 20261229130000_reserves_after_start, mais
-- as duas da administração).
alter table audit_events drop constraint audit_events_action;
alter table audit_events add constraint audit_events_action check (action in (
    'account.created', 'account.signed_in', 'account.sign_in_failed',
    'account.session_revoked', 'account.password_set', 'account.password_changed',
    'account.password_removed', 'account.email_changed', 'account.identity_linked',
    'account.identity_unlinked', 'account.profile_changed', 'account.data_exported',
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
    'team.player_removed', 'team.player_left', 'team.merged', 'team.shorthanded_kept',
    'team.seeding_changed',
    'team.withdrew',
    'participant.registered', 'participant.unregistered', 'participant.added',
    'participant.removed', 'participant.checked_in', 'participant.check_in_undone',
    'participant.withdrew', 'participant.reserve_joined', 'participant.reserve_added',
    'participant.reserve_left',
    'match.game_entered', 'match.game_corrected', 'match.game_replayed',
    'match.result_set', 'match.veto_undone', 'match.screenshot_removed',
    'admin.impersonation_started', 'admin.impersonation_ended',
    'feedback.deleted',
    'scanner.unbanned'));

comment on constraint audit_events_action on audit_events is
    'A ação é do catálogo da API (Action): ação nova pede migration.';
