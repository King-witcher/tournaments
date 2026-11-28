-- Quem saiu do torneio em andamento sem sair da comunidade: a organização o
-- tirou do time sem substituto e escolheu que ele não fica de reserva (mais
-- tarde, o próprio jogador saindo do time). Continua inscrito, como
-- histórico dos mapas que jogou, mas fora de todo time: não é reserva, não
-- entra numa substituição e não volta a um time enquanto `dropped_at` valer.
-- Ao desfazer o início, a inscrição dele sai, como a de quem deixou a
-- comunidade (`participants::delete_departed`).
--
-- Sem dados a corrigir: as colunas nascem nulas.

alter table participants
    add column dropped_at timestamptz,
    add column dropped_by bigint,
    add constraint participants_dropped_by_fkey foreign key (tenant_id, dropped_by)
        references tenant_members (tenant_id, user_id) on delete set null (dropped_by),
    add constraint participants_dropped_teamless
        check (dropped_at is null or team_id is null),
    add constraint participants_dropped_by_requires_dropped
        check (dropped_by is null or dropped_at is not null);

create index participants_dropped_by_idx on participants (tenant_id, dropped_by)
    where dropped_by is not null;

comment on column participants.dropped_at is
    'Saiu do torneio em andamento (fora de todo time, sem ser reserva); nulo: não saiu.';
comment on column participants.dropped_by is
    'Quem o tirou (a organização, ou ele mesmo); nulo se não saiu ou se a conta de quem tirou foi excluída.';
comment on constraint participants_dropped_by_fkey on participants is
    'Quem tirou é membro da comunidade; a autoria some com ele.';
comment on constraint participants_dropped_teamless on participants is
    'Quem saiu do torneio não está em nenhum time.';
comment on constraint participants_dropped_by_requires_dropped on participants is
    'Só tem autor da saída quem saiu.';

-- A saída só existe com o torneio iniciado: antes, quem não joga cancela a
-- inscrição. Trava o torneio, como os outros triggers de inscritos, para não
-- cruzar com o início desfeito.
create function participants_dropped_after_start() returns trigger
language plpgsql as $$
begin
    perform lock_tournament(new.tournament_id);
    if new.dropped_at is not null
       and (tg_op = 'INSERT' or old.dropped_at is null)
       and not tournament_started(new.tournament_id)
    then
        raise exception 'inscrito % sai do torneio % que não começou', new.user_id,
                new.tournament_id
            using errcode = 'check_violation', constraint = 'participants_dropped_after_start';
    end if;
    return new;
end $$;

create trigger participants_dropped_after_start
    before insert or update of dropped_at on participants
    for each row execute function participants_dropped_after_start();

comment on function participants_dropped_after_start() is
    'Recusa a saída do torneio (dropped_at) antes do início.';
comment on trigger participants_dropped_after_start on participants is
    'Só sai do torneio quem está num torneio iniciado.';

-- A ação nova do registro: o jogador tirado do time pela organização. O
-- check é trocado inteiro (o `Action` da API, com `account.data_exported` de
-- 20261228150000 e a ação nova depois de `team.substituted`).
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
    'team.player_removed', 'team.seeding_changed', 'team.withdrew',
    'participant.registered', 'participant.unregistered', 'participant.added',
    'participant.removed', 'participant.checked_in', 'participant.check_in_undone',
    'participant.withdrew',
    'match.game_entered', 'match.game_corrected', 'match.game_replayed',
    'match.result_set', 'match.veto_undone', 'match.screenshot_removed',
    'feedback.deleted',
    'scanner.unbanned'));

comment on constraint audit_events_action on audit_events is
    'A ação é do catálogo da API (Action): ação nova pede migration.';
