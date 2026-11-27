-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table stage_tie_decision_teams (
    tenant_id bigint not null,
    tournament_id bigint not null,
    decision_id bigint not null,
    position smallint not null,
    team_id bigint not null,
    constraint stage_tie_decision_teams_pkey PRIMARY KEY (decision_id, "position"),
    constraint stage_tie_decision_teams_team_once UNIQUE (decision_id, team_id),
    constraint stage_tie_decision_teams_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint stage_tie_decision_teams_tournament_id_decision_id_fkey FOREIGN KEY (tournament_id, decision_id) REFERENCES stage_tie_decisions(tournament_id, id) ON DELETE CASCADE,
    constraint stage_tie_decision_teams_tournament_id_team_id_fkey FOREIGN KEY (tournament_id, team_id) REFERENCES teams(tournament_id, id),
    constraint stage_tie_decision_teams_position CHECK ("position" >= 1 AND "position" <= 128)
);

CREATE INDEX stage_tie_decision_teams_team_idx ON stage_tie_decision_teams USING btree (tournament_id, team_id);

CREATE TRIGGER stage_tie_decision_teams_guard BEFORE UPDATE ON stage_tie_decision_teams FOR EACH ROW EXECUTE FUNCTION stage_tie_decision_teams_guard();
CREATE CONSTRAINT TRIGGER stage_tie_decision_teams_valid AFTER INSERT OR DELETE ON stage_tie_decision_teams DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION stage_tie_decisions_valid();

CREATE OR REPLACE FUNCTION stage_tie_decision_teams_guard()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    raise exception 'ordem da decisão de empate % não muda', old.decision_id
        using errcode = 'check_violation', constraint = 'stage_tie_decisions_immutable';
end $function$;
