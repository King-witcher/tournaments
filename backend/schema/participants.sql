-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table participants (
    tenant_id bigint not null,
    tournament_id bigint not null,
    user_id bigint not null,
    added_by bigint,
    registered_at timestamp with time zone default now() not null,
    checked_in_at timestamp with time zone,
    checked_in_by bigint,
    team_id bigint,
    -- Saiu do torneio em andamento (fora de todo time, sem ser reserva); nulo: não saiu.
    dropped_at timestamp with time zone,
    -- Quem o tirou (a organização, ou ele mesmo); nulo se não saiu ou se a conta de quem tirou foi excluída.
    dropped_by bigint,
    constraint participants_pkey PRIMARY KEY (tournament_id, user_id),
    constraint participants_added_by_fkey FOREIGN KEY (tenant_id, added_by) REFERENCES tenant_members(tenant_id, user_id) ON DELETE SET NULL (added_by),
    constraint participants_checked_in_by_fkey FOREIGN KEY (tenant_id, checked_in_by) REFERENCES tenant_members(tenant_id, user_id) ON DELETE SET NULL (checked_in_by),
    -- Quem tirou é membro da comunidade; a autoria some com ele.
    constraint participants_dropped_by_fkey FOREIGN KEY (tenant_id, dropped_by) REFERENCES tenant_members(tenant_id, user_id) ON DELETE SET NULL (dropped_by),
    constraint participants_team_id_fkey FOREIGN KEY (tournament_id, team_id) REFERENCES teams(tournament_id, id) ON DELETE SET NULL (team_id),
    constraint participants_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint participants_tenant_id_user_id_fkey FOREIGN KEY (tenant_id, user_id) REFERENCES tenant_members(tenant_id, user_id) ON DELETE CASCADE,
    constraint participants_check CHECK (checked_in_by IS NULL OR checked_in_at IS NOT NULL),
    -- Só tem autor da saída quem saiu.
    constraint participants_dropped_by_requires_dropped CHECK (dropped_by IS NULL OR dropped_at IS NOT NULL),
    -- Quem saiu do torneio não está em nenhum time.
    constraint participants_dropped_teamless CHECK (dropped_at IS NULL OR team_id IS NULL)
);

CREATE INDEX participants_added_by_idx ON participants USING btree (tenant_id, added_by) WHERE (added_by IS NOT NULL);
CREATE INDEX participants_checked_in_by_idx ON participants USING btree (tenant_id, checked_in_by) WHERE (checked_in_by IS NOT NULL);
CREATE INDEX participants_dropped_by_idx ON participants USING btree (tenant_id, dropped_by) WHERE (dropped_by IS NOT NULL);
CREATE INDEX participants_member_idx ON participants USING btree (tenant_id, user_id);
CREATE INDEX participants_team_idx ON participants USING btree (tournament_id, team_id) WHERE (team_id IS NOT NULL);

CREATE TRIGGER participants_capacity BEFORE INSERT ON participants FOR EACH ROW EXECUTE FUNCTION participants_capacity();
CREATE TRIGGER participants_captain_handover BEFORE DELETE ON participants FOR EACH ROW EXECUTE FUNCTION participants_captain_handover();
CREATE TRIGGER participants_check_in_on_entry BEFORE INSERT ON participants FOR EACH ROW EXECUTE FUNCTION participants_check_in_on_entry();
-- Só sai do torneio quem está num torneio iniciado.
CREATE TRIGGER participants_dropped_after_start BEFORE INSERT OR UPDATE OF dropped_at ON participants FOR EACH ROW EXECUTE FUNCTION participants_dropped_after_start();
CREATE TRIGGER participants_frozen_after_start BEFORE INSERT OR DELETE OR UPDATE ON participants FOR EACH ROW EXECUTE FUNCTION participants_frozen_after_start();
CREATE TRIGGER participants_member_active BEFORE INSERT ON participants FOR EACH ROW EXECUTE FUNCTION participants_member_active();
CREATE TRIGGER participants_not_in_draft BEFORE INSERT ON participants FOR EACH ROW EXECUTE FUNCTION participants_not_in_draft();
CREATE TRIGGER participants_solo_team BEFORE INSERT ON participants FOR EACH ROW EXECUTE FUNCTION participants_solo_team();
CREATE CONSTRAINT TRIGGER participants_team AFTER INSERT OR DELETE OR UPDATE ON participants DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION participants_team();

CREATE OR REPLACE FUNCTION participants_capacity()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    perform lock_tournament(new.tournament_id);
    if not tournament_started(new.tournament_id)
       and (select count(*) from participants where tournament_id = new.tournament_id)
           >= (select max_participants from tournaments where id = new.tournament_id)
    then
        raise exception 'torneio % lotado', new.tournament_id
            using errcode = 'check_violation', constraint = 'participants_capacity';
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION participants_captain_handover()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if old.team_id is not null
       and exists (select 1 from tournaments where id = old.tournament_id)
    then
        update teams t
        set captain = (select p.user_id from participants p
                       where p.tournament_id = old.tournament_id and p.team_id = old.team_id
                         and p.user_id <> old.user_id
                       order by p.registered_at, p.user_id
                       limit 1)
        where t.tournament_id = old.tournament_id and t.id = old.team_id
          and t.captain = old.user_id
          and exists (select 1 from participants p
                      where p.tournament_id = old.tournament_id and p.team_id = old.team_id
                        and p.user_id <> old.user_id);
    end if;
    return old;
end $function$;

CREATE OR REPLACE FUNCTION participants_check_in_on_entry()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if new.checked_in_at is null
       and (select status from tournaments where id = new.tournament_id) = 'check_in'
    then
        raise exception 'inscrição durante o check-in entra com check-in (torneio %)', new.tournament_id
            using errcode = 'check_violation', constraint = 'participants_check_in_on_entry';
    end if;
    return new;
end $function$;

-- Recusa a saída do torneio (dropped_at) antes do início.
CREATE OR REPLACE FUNCTION participants_dropped_after_start()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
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
end $function$;

-- Depois do início: ninguém sai; entra só no TDM sem check-in (num time, ou reserva em andamento); check-in não muda; a volta de quem saiu do torneio só em andamento.
CREATE OR REPLACE FUNCTION participants_frozen_after_start()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    perform lock_tournament(case when tg_op = 'DELETE' then old.tournament_id
                                 else new.tournament_id end);
    if tg_op = 'DELETE' then
        if tournament_started(old.tournament_id) then
            raise exception 'inscrito % de torneio iniciado', old.user_id
                using errcode = 'foreign_key_violation', constraint = 'participants_started_delete';
        end if;
        return old;
    end if;
    if tg_op = 'UPDATE'
       and (new.tenant_id, new.tournament_id, new.user_id)
           is distinct from (old.tenant_id, old.tournament_id, old.user_id)
    then
        raise exception 'torneio e membro do inscrito % não mudam', old.user_id
            using errcode = 'check_violation', constraint = 'participants_identity_immutable';
    end if;
    -- Depois do início, só entra no TDM, sem check-in: já num time (a
    -- substituição) ou, em andamento, sem time (reserva). Check-in não muda,
    -- e quem saiu do torneio só volta a reserva em andamento.
    if tournament_started(new.tournament_id)
       and ((tg_op = 'INSERT'
             and not (new.checked_in_at is null
                      and exists (select 1 from tournaments
                                  where id = new.tournament_id and mode = 'tdm'
                                    and (new.team_id is not null or status = 'in_progress'))))
            or (tg_op = 'UPDATE' and new.checked_in_at is distinct from old.checked_in_at)
            or (tg_op = 'UPDATE' and old.dropped_at is not null and new.dropped_at is null
                and not exists (select 1 from tournaments
                                where id = new.tournament_id and status = 'in_progress')))
    then
        raise exception 'torneio % já começou: inscritos e check-ins congelados',
                new.tournament_id
            using errcode = 'check_violation', constraint = 'participants_started_frozen';
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION participants_member_active()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from tenant_members
               where tenant_id = new.tenant_id and user_id = new.user_id
                 and left_at is not null)
    then
        raise exception 'membro % inativo não se inscreve', new.user_id
            using errcode = 'check_violation', constraint = 'participants_member_active';
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION participants_not_in_draft()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if (select status from tournaments where id = new.tournament_id for share) = 'draft' then
        raise exception 'torneio % é rascunho e não tem inscritos', new.tournament_id
            using errcode = 'check_violation', constraint = 'participants_not_in_draft';
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION participants_solo_team()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if new.team_id is null
       and exists (select 1 from tournaments where id = new.tournament_id and mode = 'duel')
    then
        insert into teams (tenant_id, tournament_id, captain)
        values (new.tenant_id, new.tournament_id, new.user_id)
        returning id into new.team_id;
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION participants_team()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if tg_op <> 'DELETE'
       and exists (select 1 from participants p
                   join tournaments t on t.id = p.tournament_id
                   where p.tournament_id = new.tournament_id and p.user_id = new.user_id
                     and p.team_id is null and t.mode = 'duel')
    then
        raise exception 'inscrito % do duelo sem time', new.user_id
            using errcode = 'check_violation', constraint = 'participants_duel_team';
    end if;
    if tg_op <> 'INSERT' and old.team_id is not null then
        perform check_team(old.team_id);
    end if;
    if tg_op <> 'DELETE' and new.team_id is not null then
        perform check_team(new.team_id);
    end if;
    return null;
end $function$;
