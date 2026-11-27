-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

-- Pareamento de cada rodada do suíço, gravado quando a rodada nasce; o replay da fase usa estes.
create table stage_pairings (
    tenant_id bigint not null,
    tournament_id bigint not null,
    stage smallint not null,
    round smallint not null,
    number smallint not null,
    side_a bigint not null,
    side_b bigint,
    created_at timestamp with time zone default now() not null,
    constraint stage_pairings_pkey PRIMARY KEY (tournament_id, stage, round, number),
    constraint stage_pairings_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint stage_pairings_tournament_id_side_a_fkey FOREIGN KEY (tournament_id, side_a) REFERENCES teams(tournament_id, id),
    constraint stage_pairings_tournament_id_side_b_fkey FOREIGN KEY (tournament_id, side_b) REFERENCES teams(tournament_id, id),
    constraint stage_pairings_tournament_id_stage_fkey FOREIGN KEY (tournament_id, stage) REFERENCES tournament_stages(tournament_id, "position"),
    constraint stage_pairings_number CHECK (number >= 1 AND number <= 64),
    constraint stage_pairings_round CHECK (round >= 1 AND round <= 127),
    constraint stage_pairings_sides CHECK (side_a <> side_b)
);

CREATE CONSTRAINT TRIGGER stage_pairings_delete AFTER DELETE ON stage_pairings DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION stage_pairings_delete();
CREATE TRIGGER stage_pairings_guard BEFORE INSERT OR UPDATE ON stage_pairings FOR EACH ROW EXECUTE FUNCTION stage_pairings_guard();
CREATE CONSTRAINT TRIGGER stage_pairings_valid AFTER INSERT ON stage_pairings DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION stage_pairings_valid();

CREATE OR REPLACE FUNCTION stage_pairings_delete()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if tournament_started(old.tournament_id) then
        raise exception 'pareamento do torneio iniciado % não sai', old.tournament_id
            using errcode = 'foreign_key_violation', constraint = 'stage_pairings_started_delete';
    end if;
    return null;
end $function$;

CREATE OR REPLACE FUNCTION stage_pairings_guard()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if tg_op = 'UPDATE' then
        raise exception 'pareamento % da rodada % não muda', old.number, old.round
            using errcode = 'check_violation', constraint = 'stage_pairings_immutable';
    end if;
    if not exists (select 1 from tournament_stages
                   where tournament_id = new.tournament_id and position = new.stage
                     and format = 'swiss') then
        raise exception 'pareamento gravado numa fase que não é suíço (%)', new.tournament_id
            using errcode = 'check_violation', constraint = 'stage_pairings_swiss';
    end if;
    if exists (select 1 from stage_pairings
               where tournament_id = new.tournament_id and stage = new.stage
                 and round = new.round
                 and (side_a in (new.side_a, new.side_b) or side_b in (new.side_a, new.side_b)))
    then
        raise exception 'time pareado duas vezes na rodada %', new.round
            using errcode = 'check_violation', constraint = 'stage_pairings_team_once';
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION stage_pairings_valid()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
declare
    total integer;
    last_number integer;
    bye_number integer;
begin
    if not exists (select 1 from stage_pairings
                   where tournament_id = new.tournament_id and stage = new.stage
                     and round = new.round and number = new.number) then
        return null;
    end if;
    if not tournament_started(new.tournament_id) then
        raise exception 'pareamento em torneio não iniciado (%)', new.tournament_id
            using errcode = 'check_violation', constraint = 'stage_pairings_started';
    end if;
    select count(*), max(number), max(number) filter (where side_b is null)
    into total, last_number, bye_number
    from stage_pairings
    where tournament_id = new.tournament_id and stage = new.stage and round = new.round;
    if total <> last_number
       or (bye_number is not null and bye_number <> last_number)
       or (total = 1 and bye_number is not null)
       or (new.round > 1 and not exists (
               select 1 from stage_pairings
               where tournament_id = new.tournament_id and stage = new.stage
                 and round = new.round - 1))
    then
        raise exception 'rodada % do suíço fora da sequência', new.round
            using errcode = 'check_violation', constraint = 'stage_pairings_sequence';
    end if;
    return null;
end $function$;
