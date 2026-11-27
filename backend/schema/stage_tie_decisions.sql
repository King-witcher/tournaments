-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

-- Decisão da organização para um empate do fim de uma fase de tabela com final_tie = organizer; a ordem fica em stage_tie_decision_teams.
create table stage_tie_decisions (
    id bigint generated always as identity not null,
    tenant_id bigint not null,
    tournament_id bigint not null,
    stage smallint not null,
    decided_by bigint,
    decided_at timestamp with time zone default now() not null,
    reason text,
    constraint stage_tie_decisions_pkey PRIMARY KEY (id),
    constraint stage_tie_decisions_tournament_id_id_key UNIQUE (tournament_id, id),
    constraint stage_tie_decisions_decided_by_fkey FOREIGN KEY (tenant_id, decided_by) REFERENCES tenant_members(tenant_id, user_id) ON DELETE SET NULL (decided_by),
    constraint stage_tie_decisions_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint stage_tie_decisions_tournament_id_stage_fkey FOREIGN KEY (tournament_id, stage) REFERENCES tournament_stages(tournament_id, "position"),
    constraint stage_tie_decisions_reason CHECK (length(reason) >= 1 AND length(reason) <= 280)
);

CREATE INDEX stage_tie_decisions_decided_by_idx ON stage_tie_decisions USING btree (tenant_id, decided_by) WHERE (decided_by IS NOT NULL);
CREATE INDEX stage_tie_decisions_stage_idx ON stage_tie_decisions USING btree (tournament_id, stage);

CREATE TRIGGER stage_tie_decisions_guard BEFORE INSERT OR UPDATE ON stage_tie_decisions FOR EACH ROW EXECUTE FUNCTION stage_tie_decisions_guard();
CREATE CONSTRAINT TRIGGER stage_tie_decisions_valid AFTER INSERT ON stage_tie_decisions DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION stage_tie_decisions_valid();

CREATE OR REPLACE FUNCTION stage_tie_decisions_guard()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if tg_op = 'UPDATE' then
        if old.decided_by is not null and new.decided_by is null
           and to_jsonb(new) - 'decided_by' = to_jsonb(old) - 'decided_by' then
            return new;
        end if;
        raise exception 'decisão de empate % não muda', old.id
            using errcode = 'check_violation', constraint = 'stage_tie_decisions_immutable';
    end if;
    if not exists (select 1 from tournament_stages
                   where tournament_id = new.tournament_id and position = new.stage
                     and final_tie = 'organizer') then
        raise exception 'decisão de empate numa fase sem a organização decidindo (%)',
                new.tournament_id
            using errcode = 'check_violation', constraint = 'stage_tie_decisions_organizer';
    end if;
    if not tournament_started(new.tournament_id) then
        raise exception 'decisão de empate em torneio não iniciado (%)', new.tournament_id
            using errcode = 'check_violation', constraint = 'stage_tie_decisions_started';
    end if;
    return new;
end $function$;
