-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table tournaments (
    id bigint generated always as identity not null,
    tenant_id bigint not null,
    slug text not null,
    locale text not null,
    name text not null,
    description text default ''::text not null,
    rules text default ''::text not null,
    mode text not null,
    status text default 'draft'::text not null,
    max_participants integer not null,
    created_at timestamp with time zone default now() not null,
    updated_at timestamp with time zone default now() not null,
    starts_at timestamp with time zone,
    seeding_seed bigint,
    contest_minutes integer default 10 not null,
    map_mode text default 'veto'::text not null,
    champion_phase boolean default true not null,
    veto_seconds integer default 30 not null,
    counts_for_rating boolean default true not null,
    screenshots_required boolean default false not null,
    finished_at timestamp with time zone,
    team_size smallint default 1 not null,
    team_pick_seconds integer default 60 not null,
    teams_seed bigint,
    started_at timestamp with time zone,
    admission text default 'open'::text not null,
    -- Ordem do veto de mapas (modo veto): bans_first = todos os bans, depois os picks; alternating = dois bans, os picks e o resto dos bans.
    veto_order text default 'alternating'::text not null,
    -- Nome do objeto da capa no bucket público (covers/<comunidade>/<torneio>, de quando foi enviada, /<aleatório>.<ext>); nulo: sem capa.
    cover_key text,
    invite_token text not null,
    -- Ordem das escolhas de campeão: alternating = uma por vez, O, X, X, O..., por jogador nos times; blind = janela simultânea com as escolhas escondidas até fechar; open = janela simultânea aberta, só de torneio em time que começou antes da ordem existir.
    pick_order text default 'alternating'::text not null,
    -- Quem veta os mapas e vota pelo time: captain ou anyone. Sem efeito no duelo.
    veto_by text default 'anyone'::text not null,
    -- Quem bane campeões pelo time: captain ou anyone. Sem efeito no duelo.
    ban_by text default 'anyone'::text not null,
    -- Quem escolhe os campeões: captain, por todos do time, ou each_player, cada um o próprio. Sem efeito no duelo.
    pick_by text default 'each_player'::text not null,
    -- Quem envia, confirma e contesta o resultado pelo time: captain ou anyone. Sem efeito no duelo.
    report_by text default 'anyone'::text not null,
    -- Bans de campeão de cada lado na série; valem para os dois lados em todas as partidas dela.
    bans_per_series smallint not null,
    -- Adversários podem ter o mesmo campeão na mesma partida.
    mirror boolean not null,
    -- Nos times: colegas podem ter o mesmo campeão na mesma partida. Sem efeito no duelo.
    same_team boolean not null,
    -- Quem não repete campeão entre partidas: player ou team. Nulo: pode repetir.
    no_repeat_who text,
    -- Até onde a não repetição vale: series, stage ou tournament. Nulo: pode repetir.
    no_repeat_scope text,
    -- Se o torneio tem check-in, que a organização abre pelo botão (status check_in); falso: a inscrição vai direto para em andamento.
    check_in boolean default true not null,
    -- TDM: com o torneio em andamento, o membro ativo fora dos times entra como reserva pelo botão (a organização adiciona sempre).
    reserve_signup boolean default true not null,
    constraint tournaments_pkey PRIMARY KEY (id),
    constraint tournaments_cover_key_key UNIQUE (cover_key),
    constraint tournaments_invite_token_key UNIQUE (invite_token),
    constraint tournaments_tenant_id_id_key UNIQUE (tenant_id, id),
    constraint tournaments_tenant_id_slug_key UNIQUE (tenant_id, slug),
    constraint tournaments_tenant_id_fkey FOREIGN KEY (tenant_id) REFERENCES tenants(id) ON DELETE CASCADE,
    constraint tournaments_admission_check CHECK (admission = ANY (ARRAY['open'::text, 'invite_only'::text])),
    constraint tournaments_ban_by CHECK (ban_by = ANY (ARRAY['captain'::text, 'anyone'::text])),
    constraint tournaments_bans_per_series CHECK (bans_per_series >= 0 AND bans_per_series <= 3),
    constraint tournaments_blind_needs_mirror CHECK (pick_order <> 'blind'::text OR mirror),
    constraint tournaments_check_in_enabled CHECK (status <> 'check_in'::text OR check_in),
    constraint tournaments_contest_minutes_check CHECK (contest_minutes >= 1 AND contest_minutes <= 1440),
    constraint tournaments_cover_key CHECK (cover_key ~ ('^covers/[a-z0-9]+(-[a-z0-9]+)*/[a-z0-9]+(-[a-z0-9]+)*/'::text || '[1-9A-HJ-NP-Za-km-z]{22}\.(webp|jpg)$'::text)),
    constraint tournaments_description_check CHECK (length(description) <= 2000),
    constraint tournaments_finished_at CHECK ((status = 'finished'::text) = (finished_at IS NOT NULL)),
    constraint tournaments_invite_token_format CHECK (invite_token ~ '^([1-9A-HJ-NP-Za-km-z]{22}|[2-9a-hjkmnp-z]{8})$'::text),
    constraint tournaments_locale_check CHECK (locale = ANY (ARRAY['pt'::text, 'es'::text, 'en'::text])),
    constraint tournaments_map_mode_check CHECK (map_mode = ANY (ARRAY['veto'::text, 'vote'::text, 'random'::text, 'off'::text])),
    constraint tournaments_max_participants_check CHECK (max_participants >= 2 AND max_participants <= 1024),
    constraint tournaments_mode_check CHECK (mode = ANY (ARRAY['duel'::text, 'tdm'::text])),
    constraint tournaments_mode_team_size CHECK ((mode = 'duel'::text) = (team_size = 1)),
    constraint tournaments_name_check CHECK (length(name) >= 1 AND length(name) <= 80),
    constraint tournaments_no_repeat_pair CHECK ((no_repeat_who IS NULL) = (no_repeat_scope IS NULL)),
    constraint tournaments_no_repeat_scope CHECK (no_repeat_scope = ANY (ARRAY['series'::text, 'stage'::text, 'tournament'::text])),
    constraint tournaments_no_repeat_who CHECK (no_repeat_who = ANY (ARRAY['player'::text, 'team'::text])),
    constraint tournaments_pick_by CHECK (pick_by = ANY (ARRAY['captain'::text, 'each_player'::text])),
    constraint tournaments_pick_order_check CHECK (pick_order = ANY (ARRAY['alternating'::text, 'blind'::text, 'open'::text])),
    constraint tournaments_report_by CHECK (report_by = ANY (ARRAY['captain'::text, 'anyone'::text])),
    constraint tournaments_rules_check CHECK (length(rules) <= 20000),
    constraint tournaments_slug_check CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'::text AND length(slug) >= 3 AND length(slug) <= 32),
    constraint tournaments_started_at CHECK ((status = ANY (ARRAY['in_progress'::text, 'finished'::text])) = (started_at IS NOT NULL)),
    constraint tournaments_status_check CHECK (status = ANY (ARRAY['draft'::text, 'registration'::text, 'check_in'::text, 'in_progress'::text, 'finished'::text])),
    constraint tournaments_team_pick_seconds_check CHECK (team_pick_seconds >= 15 AND team_pick_seconds <= 300),
    constraint tournaments_team_size_check CHECK (team_size >= 1 AND team_size <= 4),
    constraint tournaments_veto_by CHECK (veto_by = ANY (ARRAY['captain'::text, 'anyone'::text])),
    constraint tournaments_veto_order_check CHECK (veto_order = ANY (ARRAY['bans_first'::text, 'alternating'::text])),
    constraint tournaments_veto_seconds_check CHECK (veto_seconds >= 10 AND veto_seconds <= 300)
);

CREATE TRIGGER tournaments_cover_released AFTER DELETE OR UPDATE OF cover_key ON tournaments FOR EACH ROW EXECUTE FUNCTION tournaments_cover_released();
CREATE TRIGGER tournaments_draft_without_participants BEFORE UPDATE OF status ON tournaments FOR EACH ROW WHEN (new.status = 'draft'::text AND old.status <> 'draft'::text) EXECUTE FUNCTION tournaments_draft_without_participants();
CREATE TRIGGER tournaments_finished_at BEFORE INSERT OR UPDATE OF status ON tournaments FOR EACH ROW EXECUTE FUNCTION tournaments_finished_at();
CREATE TRIGGER tournaments_guard BEFORE UPDATE ON tournaments FOR EACH ROW EXECUTE FUNCTION tournaments_guard();
CREATE TRIGGER tournaments_invite_token_taken BEFORE INSERT OR UPDATE OF invite_token ON tournaments FOR EACH ROW EXECUTE FUNCTION invite_token_not_in_other_table();
CREATE CONSTRAINT TRIGGER tournaments_map_pool AFTER INSERT OR UPDATE OF map_mode ON tournaments DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION tournaments_map_pool();
CREATE TRIGGER tournaments_mode_teams AFTER UPDATE OF mode, team_size ON tournaments FOR EACH ROW WHEN (old.mode IS DISTINCT FROM new.mode OR old.team_size IS DISTINCT FROM new.team_size) EXECUTE FUNCTION tournaments_mode_teams();
CREATE TRIGGER tournaments_path_forgotten AFTER DELETE ON tournaments FOR EACH ROW EXECUTE FUNCTION tournaments_path_forgotten();
CREATE CONSTRAINT TRIGGER tournaments_pending_ties AFTER UPDATE OF status ON tournaments DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION stage_pending_ties_in_progress();
CREATE TRIGGER tournaments_rating_dirty AFTER UPDATE OF counts_for_rating ON tournaments FOR EACH ROW WHEN (old.counts_for_rating IS DISTINCT FROM new.counts_for_rating) EXECUTE FUNCTION rating_source_dirty();
CREATE CONSTRAINT TRIGGER tournaments_stage_required AFTER INSERT ON tournaments DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION tournaments_stage_required();
CREATE TRIGGER tournaments_started_at BEFORE INSERT OR UPDATE OF status ON tournaments FOR EACH ROW EXECUTE FUNCTION tournaments_started_at();
CREATE CONSTRAINT TRIGGER tournaments_teams_mode AFTER UPDATE OF mode, team_size ON tournaments DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN (old.mode IS DISTINCT FROM new.mode OR old.team_size IS DISTINCT FROM new.team_size) EXECUTE FUNCTION tournaments_teams_mode();
CREATE TRIGGER tournaments_tenant_deleting BEFORE INSERT OR UPDATE OF status ON tournaments FOR EACH ROW WHEN (new.status = 'in_progress'::text) EXECUTE FUNCTION tournaments_tenant_deleting();
CREATE CONSTRAINT TRIGGER tournaments_unstarted_pairings AFTER UPDATE OF status ON tournaments DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN ((old.status = ANY (ARRAY['in_progress'::text, 'finished'::text])) AND (new.status <> ALL (ARRAY['in_progress'::text, 'finished'::text]))) EXECUTE FUNCTION tournaments_unstarted_pairings();
CREATE CONSTRAINT TRIGGER tournaments_unstarted_participants AFTER UPDATE OF status ON tournaments DEFERRABLE INITIALLY DEFERRED FOR EACH ROW WHEN ((old.status = ANY (ARRAY['in_progress'::text, 'finished'::text])) AND (new.status <> ALL (ARRAY['in_progress'::text, 'finished'::text]))) EXECUTE FUNCTION tournaments_unstarted_participants();
CREATE TRIGGER tournaments_unstarted_screenshots AFTER UPDATE OF status ON tournaments FOR EACH ROW WHEN ((old.status = ANY (ARRAY['in_progress'::text, 'finished'::text])) AND (new.status <> ALL (ARRAY['in_progress'::text, 'finished'::text]))) EXECUTE FUNCTION tournaments_unstarted_screenshots();
CREATE TRIGGER tournaments_veto_frozen BEFORE UPDATE ON tournaments FOR EACH ROW EXECUTE FUNCTION tournaments_veto_frozen();

CREATE OR REPLACE FUNCTION stage_pending_ties_in_progress()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from stage_pending_ties p
               join tournaments t on t.id = p.tournament_id
               where p.tournament_id = new.id and t.status <> 'in_progress') then
        raise exception 'torneio % com empate pendente fora do andamento', new.id
            using errcode = 'check_violation', constraint = 'stage_pending_ties_in_progress';
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tournaments_cover_released()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if old.cover_key is not null
       and (tg_op = 'DELETE' or new.cover_key is distinct from old.cover_key)
    then
        perform image_released(old.cover_key, now() + interval '10 minutes');
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tournaments_draft_without_participants()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from participants where tournament_id = new.id) then
        raise exception 'torneio % tem inscritos e não volta a rascunho', new.id
            using errcode = 'check_violation', constraint = 'tournaments_draft_without_participants';
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION tournaments_finished_at()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if new.status = 'finished' then
        if tg_op = 'INSERT' or old.status <> 'finished' then
            new.finished_at := coalesce(new.finished_at, now());
        end if;
    else
        new.finished_at := null;
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION tournaments_guard()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if (new.tenant_id, new.locale) is distinct from (old.tenant_id, old.locale)
    then
        raise exception 'tenant e idioma original do torneio % não mudam', old.id
            using errcode = 'check_violation', constraint = 'tournaments_identity_immutable';
    end if;
    if new.slug <> old.slug and old.status <> 'draft' then
        raise exception 'o slug do torneio % só muda no rascunho', old.id
            using errcode = 'check_violation', constraint = 'tournaments_slug_after_draft';
    end if;
    if new.max_participants < old.max_participants
       and new.max_participants < (select count(*) from participants where tournament_id = new.id)
    then
        raise exception 'torneio % com menos vagas que inscritos', old.id
            using errcode = 'check_violation', constraint = 'tournaments_max_participants_below_registered';
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION tournaments_map_pool()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    perform check_tournament_map_pool(new.id);
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tournaments_mode_teams()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    delete from teams where tournament_id = new.id;
    if new.mode = 'duel' then
        with created as (
            insert into teams (tenant_id, tournament_id, captain)
            select tenant_id, tournament_id, user_id
            from participants
            where tournament_id = new.id
            returning id, captain
        )
        update participants p
        set team_id = c.id
        from created c
        where p.tournament_id = new.id and p.user_id = c.captain;
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tournaments_path_forgotten()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
declare
    root text := (select '/' || slug || '/' || old.slug from tenants where id = old.tenant_id);
begin
    if root is null then
        return null;
    end if;
    delete from notifications
    where user_id in (select user_id from tenant_members where tenant_id = old.tenant_id)
      and path_under(notice ->> 'path', root);
    delete from discord_messages
    where tenant_id = old.tenant_id and path_under(path, root);
    delete from outbox
    where event ->> 'kind' in ('notice', 'announce')
      and path_under(event #>> array[event ->> 'kind', 'path'], root);
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tournaments_stage_required()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    perform check_tournament_stages(new.id);
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tournaments_started_at()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if new.status in ('in_progress', 'finished') then
        if tg_op = 'INSERT' or old.status not in ('in_progress', 'finished') then
            new.started_at := coalesce(new.started_at, now());
        end if;
    else
        new.started_at := null;
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION tournaments_teams_mode()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
declare
    team bigint;
begin
    if not exists (select 1 from tournaments where id = new.id) then
        return null;
    end if;
    for team in select id from teams where tournament_id = new.id loop
        perform check_team(team);
    end loop;
    if new.mode = 'duel'
       and exists (select 1 from participants where tournament_id = new.id and team_id is null)
    then
        raise exception 'inscrito do duelo % sem time', new.id
            using errcode = 'check_violation', constraint = 'participants_duel_team';
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tournaments_tenant_deleting()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
declare
    due timestamptz;
begin
    select deletion_due_at into due from tenants where id = new.tenant_id for share;
    if due is not null then
        raise exception 'tenant % tem a exclusão agendada, e o torneio % não começa', new.tenant_id, new.id
            using errcode = 'check_violation', constraint = 'tournaments_tenant_deleting';
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION tournaments_unstarted_pairings()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from tournaments where id = new.id)
       and not tournament_started(new.id)
       and exists (select 1 from stage_pairings where tournament_id = new.id)
    then
        raise exception 'torneio % não começou e tem pareamento', new.id
            using errcode = 'check_violation', constraint = 'stage_pairings_started';
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tournaments_unstarted_participants()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from tournaments where id = new.id)
       and not tournament_started(new.id)
    then
        if exists (select 1 from participants p
                   join tenant_members m on m.tenant_id = p.tenant_id and m.user_id = p.user_id
                   where p.tournament_id = new.id and m.left_at is not null)
        then
            raise exception 'torneio % não começou e tem inscrito inativo', new.id
                using errcode = 'check_violation', constraint = 'participants_member_active';
        end if;
        if exists (select 1 from teams
                   where tournament_id = new.id and withdrawn_at is not null)
        then
            raise exception 'torneio % não começou e tem desistente', new.id
                using errcode = 'check_violation', constraint = 'teams_withdrawn_started';
        end if;
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tournaments_unstarted_screenshots()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    delete from match_screenshots where tournament_id = new.id;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tournaments_veto_frozen()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if old.status in ('in_progress', 'finished') and new.status in ('in_progress', 'finished')
       and (new.map_mode, new.champion_phase, new.veto_seconds, new.team_pick_seconds,
            new.veto_order, new.pick_order, new.veto_by, new.ban_by, new.pick_by, new.report_by,
            new.bans_per_series, new.mirror, new.same_team, new.no_repeat_who, new.no_repeat_scope)
           is distinct from (old.map_mode, old.champion_phase, old.veto_seconds,
                             old.team_pick_seconds, old.veto_order, old.pick_order,
                             old.veto_by, old.ban_by, old.pick_by, old.report_by,
                             old.bans_per_series, old.mirror, old.same_team, old.no_repeat_who,
                             old.no_repeat_scope)
    then
        raise exception 'torneio % já começou: configuração do veto congelada', old.id
            using errcode = 'check_violation', constraint = 'tournaments_veto_started_frozen';
    end if;
    if old.status in ('in_progress', 'finished') and new.status in ('in_progress', 'finished')
       and (new.mode, new.team_size) is distinct from (old.mode, old.team_size)
    then
        raise exception 'torneio % já começou: modo e tamanho do time congelados', old.id
            using errcode = 'check_violation', constraint = 'tournaments_mode_started_frozen';
    end if;
    return new;
end $function$;
