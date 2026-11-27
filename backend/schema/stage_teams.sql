-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

-- Fases 2 em diante: o check-in de cada time na fase e o seed dele nela, gravado quando a fase começa.
create table stage_teams (
    tenant_id bigint not null,
    tournament_id bigint not null,
    stage smallint not null,
    team_id bigint not null,
    checked_in_at timestamp with time zone,
    checked_in_by bigint,
    seed smallint,
    constraint stage_teams_pkey PRIMARY KEY (tournament_id, stage, team_id),
    constraint stage_teams_seed_once UNIQUE (tournament_id, stage, seed),
    constraint stage_teams_checked_in_by_fkey FOREIGN KEY (tenant_id, checked_in_by) REFERENCES tenant_members(tenant_id, user_id) ON DELETE SET NULL (checked_in_by),
    constraint stage_teams_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint stage_teams_tournament_id_stage_fkey FOREIGN KEY (tournament_id, stage) REFERENCES tournament_stages(tournament_id, "position") ON DELETE CASCADE,
    constraint stage_teams_tournament_id_team_id_fkey FOREIGN KEY (tournament_id, team_id) REFERENCES teams(tournament_id, id),
    constraint stage_teams_checked_in_by CHECK (checked_in_by IS NULL OR checked_in_at IS NOT NULL),
    constraint stage_teams_present CHECK (checked_in_at IS NOT NULL OR seed IS NOT NULL),
    constraint stage_teams_seed CHECK (seed >= 1 AND seed <= 1024),
    constraint stage_teams_stage CHECK (stage >= 2 AND stage <= 4)
);

CREATE INDEX stage_teams_checked_in_by_idx ON stage_teams USING btree (tenant_id, checked_in_by) WHERE (checked_in_by IS NOT NULL);
CREATE INDEX stage_teams_team_idx ON stage_teams USING btree (tournament_id, team_id);

CREATE TRIGGER stage_teams_guard BEFORE INSERT OR DELETE OR UPDATE ON stage_teams FOR EACH ROW EXECUTE FUNCTION stage_teams_guard();
CREATE CONSTRAINT TRIGGER stage_teams_seeds AFTER INSERT OR DELETE OR UPDATE ON stage_teams DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION stage_teams_seeds();

CREATE OR REPLACE FUNCTION stage_teams_guard()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
declare
    opened timestamptz;
    started timestamptz;
begin
    perform lock_tournament(case when tg_op = 'DELETE' then old.tournament_id
                                 else new.tournament_id end);
    if tg_op = 'DELETE' then
        if tournament_started(old.tournament_id)
           and exists (select 1 from tournament_stages
                       where tournament_id = old.tournament_id and position = old.stage
                         and started_at is not null)
        then
            raise exception 'time % da fase % já começada', old.team_id, old.stage
                using errcode = 'foreign_key_violation', constraint = 'stage_teams_started_delete';
        end if;
        return old;
    end if;
    if tg_op = 'UPDATE'
       and (new.tenant_id, new.tournament_id, new.stage, new.team_id)
           is distinct from (old.tenant_id, old.tournament_id, old.stage, old.team_id)
    then
        raise exception 'o time e a fase da linha % não mudam', old.team_id
            using errcode = 'check_violation', constraint = 'stage_teams_identity_immutable';
    end if;
    select s.check_in_opened_at, s.started_at into opened, started
    from tournament_stages s
    where s.tournament_id = new.tournament_id and s.position = new.stage;
    if ((tg_op = 'INSERT' and new.seed is not null)
        or (tg_op = 'UPDATE' and new.seed is distinct from old.seed))
       and started is not null
    then
        raise exception 'fase % já começou: seeds congelados', new.stage
            using errcode = 'check_violation', constraint = 'stage_teams_seed_frozen';
    end if;
    if ((tg_op = 'INSERT' and new.checked_in_at is not null)
        or (tg_op = 'UPDATE' and new.checked_in_at is distinct from old.checked_in_at))
       and (started is not null or opened is null)
    then
        raise exception 'check-in da fase % fechado', new.stage
            using errcode = 'check_violation', constraint = 'stage_teams_check_in_closed';
    end if;
    if tg_op = 'INSERT' and not (
        (new.stage = 2 and exists (select 1 from teams t
                                   where t.tournament_id = new.tournament_id
                                     and t.id = new.team_id and t.seed is not null))
        or (new.stage > 2 and exists (select 1 from stage_teams p
                                      where p.tournament_id = new.tournament_id
                                        and p.stage = new.stage - 1
                                        and p.team_id = new.team_id and p.seed is not null)))
    then
        raise exception 'o time % não jogou a fase anterior à %', new.team_id, new.stage
            using errcode = 'check_violation', constraint = 'stage_teams_previous';
    end if;
    return new;
end $function$;
