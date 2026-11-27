-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

-- Fase de tabela com empate do fim esperando a decisão da organização (final_tie = organizer), enquanto espera.
create table stage_pending_ties (
    tenant_id bigint not null,
    tournament_id bigint not null,
    stage smallint not null,
    since timestamp with time zone default now() not null,
    constraint stage_pending_ties_pkey PRIMARY KEY (tournament_id, stage),
    constraint stage_pending_ties_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint stage_pending_ties_tournament_id_stage_fkey FOREIGN KEY (tournament_id, stage) REFERENCES tournament_stages(tournament_id, "position")
);

CREATE TRIGGER stage_pending_ties_guard BEFORE INSERT OR UPDATE ON stage_pending_ties FOR EACH ROW EXECUTE FUNCTION stage_pending_ties_guard();
CREATE CONSTRAINT TRIGGER stage_pending_ties_valid AFTER INSERT OR UPDATE ON stage_pending_ties DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION stage_pending_ties_valid();

CREATE OR REPLACE FUNCTION stage_pending_ties_guard()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if not exists (select 1 from tournament_stages
                   where tournament_id = new.tournament_id and position = new.stage
                     and final_tie = 'organizer') then
        raise exception 'empate pendente numa fase sem a organização decidindo (%)',
                new.tournament_id
            using errcode = 'check_violation', constraint = 'stage_pending_ties_organizer';
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION stage_pending_ties_valid()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from stage_pending_ties p
               join tournaments t on t.id = p.tournament_id
               where p.tournament_id = new.tournament_id and p.stage = new.stage
                 and t.status <> 'in_progress') then
        raise exception 'empate pendente fora do andamento (%)', new.tournament_id
            using errcode = 'check_violation', constraint = 'stage_pending_ties_in_progress';
    end if;
    return null;
end $function$;
