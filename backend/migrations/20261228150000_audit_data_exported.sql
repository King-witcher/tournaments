-- A cópia dos dados da conta (`GET /me/export`; docs/decisions/legal.md,
-- "Cópia dos dados") vai ao registro de auditoria como `account.data_exported`,
-- com o IP e o navegador, como os outros eventos de conta. O check do catálogo
-- é trocado inteiro (o mesmo `Action` da API, com a ação nova depois de
-- `account.profile_changed`).
--
-- Dados existentes: só acrescenta um valor aceito, nada a corrigir.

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
    'team.seeding_changed', 'team.withdrew',
    'participant.registered', 'participant.unregistered', 'participant.added',
    'participant.removed', 'participant.checked_in', 'participant.check_in_undone',
    'participant.withdrew',
    'match.game_entered', 'match.game_corrected', 'match.game_replayed',
    'match.result_set', 'match.veto_undone', 'match.screenshot_removed',
    'feedback.deleted',
    'scanner.unbanned'));

comment on constraint audit_events_action on audit_events is
    'O catálogo inteiro das ações, o mesmo do Action da API.';
