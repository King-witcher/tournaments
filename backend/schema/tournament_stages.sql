-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table tournament_stages (
    id bigint generated always as identity not null,
    tournament_id bigint not null,
    position smallint not null,
    -- elimination, round_robin, swiss ou placement; diz quais das outras colunas valem (tournament_stages_shape).
    format text not null,
    -- Melhor de N: ímpar; no round robin, também par. Das partidas comuns na eliminação, de todas nas outras fases.
    best_of smallint not null,
    -- Melhor de N da final (simples) ou da grande final e do reset (dupla). Nulo fora da eliminação.
    finals_best_of smallint,
    -- Eliminação: single ou double. Nulo fora da eliminação.
    bracket text,
    -- Eliminação dupla: há segunda série se o campeão da chave de baixo vence a grande final. Nulo nas outras.
    grand_final_reset boolean,
    -- Suíço: rodadas, de 1 a 127. Nulo: automático (e sempre fora do suíço).
    rounds smallint,
    -- Fases de tabela: os desempates em ordem (head_to_head, map_diff, frag_diff, lower_rating e, só no suíço, buchholz), entre o primeiro critério e a ordem da chave, que são fixos. Vazio: decide a ordem da chave. Nulo na eliminação.
    tiebreakers text[],
    -- Fases de tabela: quem decide o empate que sobra depois de todos os critérios, no fim da fase: seed (a ordem da chave) ou organizer (a organização). Nulo na eliminação e na disputa de posições.
    final_tie text,
    -- Fases 2 em diante: quantos da fase anterior entram, pela classificação final dela (os disponíveis, de cima para baixo). Nulo: todos.
    advance smallint,
    -- Fases 2 em diante: só entra quem confirmar presença (stage_teams.checked_in_at), com o check-in aberto pela organização.
    check_in boolean default false not null,
    -- Quando a fase começou (a 1, com o torneio). Nulo: ainda não.
    started_at timestamp with time zone,
    -- Quando a organização abriu o check-in da fase; fecha quando ela começa. Nulo: não abriu.
    check_in_opened_at timestamp with time zone,
    -- Quando a fase terminou (todas as séries decididas e nenhum empate esperando a organização). Nulo: não terminou, ou uma correção a reabriu.
    finished_at timestamp with time zone,
    constraint tournament_stages_pkey PRIMARY KEY (id),
    constraint tournament_stages_tournament_id_position_key UNIQUE (tournament_id, "position"),
    constraint tournament_stages_tournament_id_fkey FOREIGN KEY (tournament_id) REFERENCES tournaments(id) ON DELETE CASCADE,
    constraint tournament_stages_advance CHECK (advance >= 2 AND advance <= 1024),
    constraint tournament_stages_best_of CHECK (best_of >= 1 AND best_of <= 255 AND ((best_of::integer % 2) = 1 OR format = 'round_robin'::text)),
    constraint tournament_stages_bracket CHECK (bracket = ANY (ARRAY['single'::text, 'double'::text])),
    constraint tournament_stages_buchholz_swiss CHECK (format = 'swiss'::text OR NOT ('buchholz'::text = ANY (tiebreakers))),
    constraint tournament_stages_check_in_opened CHECK (check_in_opened_at IS NULL OR check_in),
    constraint tournament_stages_entry_first CHECK ("position" > 1 OR advance IS NULL AND NOT check_in),
    constraint tournament_stages_final_tie CHECK (final_tie = ANY (ARRAY['seed'::text, 'organizer'::text])),
    constraint tournament_stages_finals_best_of CHECK (finals_best_of >= 1 AND finals_best_of <= 255 AND (finals_best_of::integer % 2) = 1),
    constraint tournament_stages_finished_started CHECK (finished_at IS NULL OR started_at IS NOT NULL),
    constraint tournament_stages_format CHECK (format = ANY (ARRAY['elimination'::text, 'round_robin'::text, 'swiss'::text, 'placement'::text])),
    constraint tournament_stages_position_check CHECK ("position" >= 1),
    constraint tournament_stages_position_max CHECK ("position" <= 4),
    constraint tournament_stages_rounds CHECK (rounds >= 1 AND rounds <= 127),
    constraint tournament_stages_shape CHECK (
    CASE format
        WHEN 'elimination'::text THEN finals_best_of IS NOT NULL AND bracket IS NOT NULL AND (grand_final_reset IS NOT NULL) = (bracket = 'double'::text) AND rounds IS NULL AND tiebreakers IS NULL AND final_tie IS NULL
        WHEN 'round_robin'::text THEN finals_best_of IS NULL AND bracket IS NULL AND grand_final_reset IS NULL AND rounds IS NULL AND tiebreakers IS NOT NULL AND final_tie IS NOT NULL
        WHEN 'swiss'::text THEN finals_best_of IS NULL AND bracket IS NULL AND grand_final_reset IS NULL AND tiebreakers IS NOT NULL AND final_tie IS NOT NULL
        WHEN 'placement'::text THEN finals_best_of IS NULL AND bracket IS NULL AND grand_final_reset IS NULL AND rounds IS NULL AND tiebreakers IS NULL AND final_tie IS NULL
        ELSE false
    END),
    constraint tournament_stages_tiebreakers CHECK (tiebreakers <@ ARRAY['head_to_head'::text, 'map_diff'::text, 'frag_diff'::text, 'buchholz'::text, 'lower_rating'::text] AND COALESCE(array_ndims(tiebreakers), 1) = 1 AND COALESCE(array_lower(tiebreakers, 1), 1) = 1 AND cardinality(array_positions(tiebreakers, 'head_to_head'::text)) <= 1 AND cardinality(array_positions(tiebreakers, 'map_diff'::text)) <= 1 AND cardinality(array_positions(tiebreakers, 'frag_diff'::text)) <= 1 AND cardinality(array_positions(tiebreakers, 'buchholz'::text)) <= 1 AND cardinality(array_positions(tiebreakers, 'lower_rating'::text)) <= 1)
);

CREATE TRIGGER tournament_stages_frozen_after_start BEFORE INSERT OR DELETE OR UPDATE ON tournament_stages FOR EACH ROW EXECUTE FUNCTION tournament_stages_frozen_after_start();
CREATE CONSTRAINT TRIGGER tournament_stages_map_pool AFTER INSERT OR UPDATE ON tournament_stages DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION tournament_map_pool_changed();
CREATE CONSTRAINT TRIGGER tournament_stages_required AFTER DELETE OR UPDATE OF tournament_id ON tournament_stages DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION tournament_stages_required();
CREATE CONSTRAINT TRIGGER tournament_stages_seeds AFTER UPDATE OF started_at ON tournament_stages DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION stage_teams_seeds();
CREATE CONSTRAINT TRIGGER tournament_stages_sequence AFTER INSERT OR DELETE OR UPDATE ON tournament_stages DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION tournament_stages_sequence();

CREATE OR REPLACE FUNCTION tournament_stages_frozen_after_start()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    perform lock_tournament(case when tg_op = 'DELETE' then old.tournament_id
                                 else new.tournament_id end);
    if tg_op = 'DELETE' then
        if tournament_started(old.tournament_id)
           and (old.started_at is not null or old.position = 1)
        then
            raise exception 'fase % de torneio iniciado', old.id
                using errcode = 'foreign_key_violation', constraint = 'tournament_stages_started_delete';
        end if;
        return old;
    end if;
    if tg_op = 'INSERT' then
        if tournament_started(new.tournament_id) then
            raise exception 'torneio % já começou: fase nova não entra', new.tournament_id
                using errcode = 'check_violation', constraint = 'tournament_stages_started_frozen';
        end if;
        return new;
    end if;
    if tournament_started(old.tournament_id)
       and (old.started_at is not null or old.position = 1)
       and (new.tournament_id, new.position, new.format, new.best_of, new.finals_best_of,
            new.bracket, new.grand_final_reset, new.rounds, new.tiebreakers, new.final_tie,
            new.advance, new.check_in)
           is distinct from
           (old.tournament_id, old.position, old.format, old.best_of, old.finals_best_of,
            old.bracket, old.grand_final_reset, old.rounds, old.tiebreakers, old.final_tie,
            old.advance, old.check_in)
    then
        raise exception 'torneio % já começou: fase % congelada', old.tournament_id, old.position
            using errcode = 'check_violation', constraint = 'tournament_stages_started_frozen';
    end if;
    return new;
end $function$;

CREATE OR REPLACE FUNCTION tournament_stages_required()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    perform check_tournament_stages(old.tournament_id);
    return null;
end $function$;

CREATE OR REPLACE FUNCTION tournament_stages_sequence()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if tg_op <> 'INSERT' then
        perform check_tournament_stage_sequence(old.tournament_id);
    end if;
    if tg_op <> 'DELETE' then
        perform check_tournament_stage_sequence(new.tournament_id);
    end if;
    return null;
end $function$;
