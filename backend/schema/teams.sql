-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table teams (
    id bigint generated always as identity not null,
    tenant_id bigint not null,
    tournament_id bigint not null,
    name text,
    captain bigint not null,
    seed integer,
    withdrawn_at timestamp with time zone,
    withdrawn_by bigint,
    created_at timestamp with time zone default now() not null,
    -- Rating do time congelado no início do torneio, em centésimos: a média dos jogadores (o inicial da comunidade para quem não tem), vezes 100, arredondada. Só nos torneios com o menor rating entre os desempates; nulo antes do início e nos outros. Com até 4 jogadores por time, médias diferentes nunca dão o mesmo valor.
    rating_at_start integer,
    -- Desde quando o time da chave está desfalcado com a organização avisada; nulo: não está (ou ela o manteve assim).
    shorthanded_since timestamp with time zone,
    -- Jogadores ativos com que a organização manteve o time desfalcado; nulo: não manteve, ou o time se completou.
    shorthanded_kept smallint,
    -- Desde quando o time da chave não tem mais série a jogar no torneio em andamento (eliminado, ou com tudo jogado na fase e sem fase seguinte por vir); nulo: ainda joga.
    bracket_done_at timestamp with time zone,
    constraint teams_pkey PRIMARY KEY (id),
    constraint teams_tournament_id_id_key UNIQUE (tournament_id, id),
    constraint teams_tournament_id_seed_key UNIQUE (tournament_id, seed),
    constraint teams_captain_fkey FOREIGN KEY (tournament_id, captain) REFERENCES participants(tournament_id, user_id) ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
    constraint teams_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint teams_withdrawn_by_fkey FOREIGN KEY (tenant_id, withdrawn_by) REFERENCES tenant_members(tenant_id, user_id) ON DELETE SET NULL (withdrawn_by),
    -- Só o time da chave fica sem série a jogar.
    constraint teams_bracket_done_seeded CHECK (bracket_done_at IS NULL OR seed IS NOT NULL),
    constraint teams_name_check CHECK (char_length(name) >= 1 AND char_length(name) <= 40),
    constraint teams_rating_at_start_seeded CHECK (rating_at_start IS NULL OR seed IS NOT NULL),
    constraint teams_seed_check CHECK (seed >= 1),
    -- O número de ativos mantido não é negativo.
    constraint teams_shorthanded_kept_check CHECK (shorthanded_kept >= 0),
    constraint teams_withdrawn_by_check CHECK (withdrawn_by IS NULL OR withdrawn_at IS NOT NULL),
    constraint teams_withdrawn_seeded CHECK (withdrawn_at IS NULL OR seed IS NOT NULL)
);

-- Capitão de um time só entre os que não desistiram.
CREATE UNIQUE INDEX teams_captain_key ON teams USING btree (tournament_id, captain) WHERE (withdrawn_at IS NULL);
CREATE UNIQUE INDEX teams_name_key ON teams USING btree (tournament_id, lower(name)) WHERE (name IS NOT NULL);
CREATE INDEX teams_withdrawn_by_idx ON teams USING btree (tenant_id, withdrawn_by) WHERE (withdrawn_by IS NOT NULL);

CREATE TRIGGER teams_frozen_after_start BEFORE INSERT OR DELETE OR UPDATE ON teams FOR EACH ROW EXECUTE FUNCTION teams_frozen_after_start();
CREATE CONSTRAINT TRIGGER teams_members AFTER INSERT OR UPDATE ON teams DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION teams_members();
CREATE TRIGGER teams_withdrawal BEFORE INSERT OR UPDATE OF withdrawn_at ON teams FOR EACH ROW EXECUTE FUNCTION teams_withdrawal();

CREATE OR REPLACE FUNCTION teams_frozen_after_start()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    perform lock_tournament(case when tg_op = 'DELETE' then old.tournament_id
                                 else new.tournament_id end);
    if tg_op = 'DELETE' then
        if tournament_started(old.tournament_id) then
            raise exception 'time % de torneio iniciado', old.id
                using errcode = 'foreign_key_violation', constraint = 'teams_started_delete';
        end if;
        return old;
    end if;
    if tg_op = 'UPDATE'
       and (new.tenant_id, new.tournament_id) is distinct from (old.tenant_id, old.tournament_id)
    then
        raise exception 'torneio do time % não muda', old.id
            using errcode = 'check_violation', constraint = 'teams_identity_immutable';
    end if;
    if tournament_started(new.tournament_id)
       and (tg_op = 'INSERT'
            or new.seed is distinct from old.seed
            or new.rating_at_start is distinct from old.rating_at_start)
    then
        raise exception 'torneio % já começou: times e seeds congelados', new.tournament_id
            using errcode = 'check_violation', constraint = 'teams_started_frozen';
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION teams_members()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    perform check_team(new.id);
    return null;
end $function$;

CREATE OR REPLACE FUNCTION teams_withdrawal()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if tg_op = 'UPDATE' and old.withdrawn_at is not null
       and new.withdrawn_at is distinct from old.withdrawn_at
    then
        raise exception 'a desistência do time % não se desfaz', old.id
            using errcode = 'check_violation', constraint = 'teams_withdrawal_final';
    end if;
    if new.withdrawn_at is not null
       and (tg_op = 'INSERT' or old.withdrawn_at is null)
       and not exists (select 1 from tournaments
                       where id = new.tournament_id and status = 'in_progress')
    then
        raise exception 'desistência só com o torneio % em andamento', new.tournament_id
            using errcode = 'check_violation', constraint = 'teams_withdrawal_in_progress';
    end if;
    return new;
end $function$;
