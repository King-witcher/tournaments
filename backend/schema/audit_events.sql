-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

-- Registro de auditoria: quem fez o quê. Gravado na transação da ação; retenção de 1 ano.
create table audit_events (
    id bigint generated always as identity not null,
    action text not null,
    origin text not null,
    actor_id bigint,
    tenant_id bigint,
    tenant_label text,
    tournament_id bigint,
    tournament_label text,
    target_type text,
    target_id bigint,
    target_label text,
    details jsonb default '{}'::jsonb not null,
    changes jsonb default '{}'::jsonb not null,
    -- De onde veio o pedido: só nos eventos de conta. Fica na conta excluída (o rastro), até a retenção de 1 ano.
    ip inet,
    user_agent text,
    created_at timestamp with time zone default now() not null,
    -- O superadmin que agia como quem agiu (actor_id), personificando a conta; nulo: a própria pessoa agiu.
    impersonator_id bigint,
    constraint audit_events_pkey PRIMARY KEY (id),
    constraint audit_events_actor_id_fkey FOREIGN KEY (actor_id) REFERENCES users(id) ON DELETE SET NULL,
    constraint audit_events_impersonator_id_fkey FOREIGN KEY (impersonator_id) REFERENCES users(id) ON DELETE SET NULL,
    constraint audit_events_account_target CHECK (NOT starts_with(action, 'account.'::text) OR target_type = 'user'::text),
    -- A ação é do catálogo da API (Action): ação nova pede migration.
    constraint audit_events_action CHECK (action = ANY (ARRAY['account.created'::text, 'account.signed_in'::text, 'account.sign_in_failed'::text, 'account.session_revoked'::text, 'account.password_set'::text, 'account.password_changed'::text, 'account.password_removed'::text, 'account.email_changed'::text, 'account.identity_linked'::text, 'account.identity_unlinked'::text, 'account.profile_changed'::text, 'account.data_exported'::text, 'account.deletion_scheduled'::text, 'account.deletion_cancelled'::text, 'account.deleted'::text, 'tenant.created'::text, 'tenant.settings_changed'::text, 'tenant.ownership_transferred'::text, 'tenant.deletion_scheduled'::text, 'tenant.deletion_cancelled'::text, 'tenant.deleted'::text, 'member.joined'::text, 'member.left'::text, 'member.removed'::text, 'member.role_changed'::text, 'member.nickname_changed'::text, 'invite.rotated'::text, 'discord.webhook_changed'::text, 'rating.settings_changed'::text, 'rating.adjusted'::text, 'tournament.created'::text, 'tournament.settings_changed'::text, 'tournament.translation_changed'::text, 'tournament.published'::text, 'tournament.unpublished'::text, 'tournament.check_in_opened'::text, 'tournament.check_in_closed'::text, 'tournament.started'::text, 'tournament.start_undone'::text, 'tournament.deleted'::text, 'stage.check_in_opened'::text, 'stage.started'::text, 'stage.start_undone'::text, 'stage.tie_decided'::text, 'team.drawn'::text, 'team.formation_changed'::text, 'team.roster_changed'::text, 'team.substituted'::text, 'team.player_removed'::text, 'team.player_left'::text, 'team.merged'::text, 'team.shorthanded_kept'::text, 'team.seeding_changed'::text, 'team.withdrew'::text, 'participant.registered'::text, 'participant.unregistered'::text, 'participant.added'::text, 'participant.removed'::text, 'participant.checked_in'::text, 'participant.check_in_undone'::text, 'participant.withdrew'::text, 'participant.reserve_joined'::text, 'participant.reserve_added'::text, 'participant.reserve_left'::text, 'match.game_entered'::text, 'match.game_corrected'::text, 'match.game_replayed'::text, 'match.result_set'::text, 'match.veto_undone'::text, 'match.screenshot_removed'::text, 'admin.impersonation_started'::text, 'admin.impersonation_ended'::text, 'feedback.deleted'::text, 'scanner.unbanned'::text])),
    constraint audit_events_changes CHECK (audit_changes_valid(changes)),
    constraint audit_events_details CHECK (jsonb_typeof(details) = 'object'::text),
    -- Quem personificava acompanha quem agiu e não é a mesma pessoa.
    constraint audit_events_impersonator CHECK (impersonator_id IS NULL OR actor_id IS NOT NULL AND impersonator_id <> actor_id),
    constraint audit_events_origin CHECK (origin = ANY (ARRAY['user'::text, 'system'::text])),
    constraint audit_events_request CHECK (starts_with(action, 'account.'::text) OR ip IS NULL AND user_agent IS NULL),
    -- Conta, administração, feedback e scanner nunca são de uma comunidade; o resto sempre é.
    constraint audit_events_scope CHECK ((tenant_id IS NULL) = (split_part(action, '.'::text, 1) = ANY (ARRAY['account'::text, 'admin'::text, 'feedback'::text, 'scanner'::text]))),
    constraint audit_events_system_actor CHECK (origin = 'user'::text OR actor_id IS NULL),
    constraint audit_events_target CHECK (target_type IS NOT NULL OR target_id IS NULL AND target_label IS NULL),
    constraint audit_events_target_label CHECK (char_length(target_label) >= 1 AND char_length(target_label) <= 200),
    constraint audit_events_target_type CHECK (target_type = ANY (ARRAY['user'::text, 'tenant'::text, 'tournament'::text, 'stage'::text, 'match'::text, 'game'::text, 'team'::text, 'feedback'::text, 'scanner'::text])),
    constraint audit_events_target_user CHECK (target_type IS DISTINCT FROM 'user'::text OR target_id IS NOT NULL AND target_label IS NULL),
    constraint audit_events_tenant_label CHECK (char_length(tenant_label) >= 1 AND char_length(tenant_label) <= 200),
    constraint audit_events_tenant_labeled CHECK ((tenant_id IS NULL) = (tenant_label IS NULL)),
    constraint audit_events_tournament_in_tenant CHECK (tournament_id IS NULL OR tenant_id IS NOT NULL),
    constraint audit_events_tournament_label CHECK (char_length(tournament_label) >= 1 AND char_length(tournament_label) <= 200),
    constraint audit_events_tournament_labeled CHECK ((tournament_id IS NULL) = (tournament_label IS NULL)),
    constraint audit_events_user_agent CHECK (char_length(user_agent) >= 1 AND char_length(user_agent) <= 256)
);

CREATE INDEX audit_events_actor_idx ON audit_events USING btree (actor_id, created_at DESC, id DESC) WHERE (actor_id IS NOT NULL);
CREATE INDEX audit_events_created_idx ON audit_events USING btree (created_at DESC, id DESC);
-- O que um superadmin fez como outras contas (o filtro de pessoa da administração).
CREATE INDEX audit_events_impersonator_idx ON audit_events USING btree (impersonator_id, created_at DESC, id DESC) WHERE (impersonator_id IS NOT NULL);
CREATE INDEX audit_events_target_user_idx ON audit_events USING btree (target_id, created_at DESC, id DESC) WHERE (target_type = 'user'::text);
CREATE INDEX audit_events_tenant_idx ON audit_events USING btree (tenant_id, created_at DESC, id DESC) WHERE (tenant_id IS NOT NULL);
CREATE INDEX audit_events_tournament_idx ON audit_events USING btree (tournament_id, created_at DESC, id DESC) WHERE (tournament_id IS NOT NULL);

CREATE OR REPLACE FUNCTION audit_changes_valid(changes jsonb)
 RETURNS boolean
 LANGUAGE sql
 IMMUTABLE
AS $function$
    select case when jsonb_typeof(changes) = 'object' then not exists (
        select 1 from jsonb_each(changes) as c
        where case when jsonb_typeof(c.value) = 'object'
                   then not (c.value = '{}'::jsonb
                             or (c.value ?& array['from', 'to']
                                 and (select count(*) from jsonb_object_keys(c.value)) = 2))
                   else true end)
    else false end
$function$;
