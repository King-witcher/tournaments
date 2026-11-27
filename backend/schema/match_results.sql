-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table match_results (
    id bigint generated always as identity not null,
    tenant_id bigint not null,
    tournament_id bigint not null,
    stage smallint not null,
    match_key text not null,
    best_of smallint not null,
    side_a bigint not null,
    side_b bigint not null,
    status text not null,
    -- Quem venceu a série; nulo só na série par empatada, com metade dos mapas para cada lado.
    winner bigint,
    a_wins smallint,
    b_wins smallint,
    reported_side text,
    reported_by bigint,
    reported_at timestamp with time zone default now() not null,
    confirm_by timestamp with time zone,
    contested_by bigint,
    contested_at timestamp with time zone,
    contest_comment text,
    confirmed_via text,
    confirmed_by bigint,
    confirmed_at timestamp with time zone,
    position integer,
    constraint match_results_pkey PRIMARY KEY (id),
    constraint match_results_tournament_id_position_key UNIQUE (tournament_id, "position"),
    constraint match_results_tournament_id_stage_match_key_key UNIQUE (tournament_id, stage, match_key),
    constraint match_results_confirmed_by_fkey FOREIGN KEY (confirmed_by) REFERENCES users(id) ON DELETE SET NULL,
    constraint match_results_contested_by_fkey FOREIGN KEY (contested_by) REFERENCES users(id) ON DELETE SET NULL,
    constraint match_results_reported_by_fkey FOREIGN KEY (reported_by) REFERENCES users(id) ON DELETE SET NULL,
    constraint match_results_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint match_results_tournament_id_side_a_fkey FOREIGN KEY (tournament_id, side_a) REFERENCES teams(tournament_id, id),
    constraint match_results_tournament_id_side_b_fkey FOREIGN KEY (tournament_id, side_b) REFERENCES teams(tournament_id, id),
    constraint match_results_tournament_id_stage_fkey FOREIGN KEY (tournament_id, stage) REFERENCES tournament_stages(tournament_id, "position"),
    constraint match_results_best_of_check CHECK (best_of >= 1 AND best_of <= 255 AND ((best_of::integer % 2) = 1 OR match_key ~ '^rr-'::text)),
    constraint match_results_check CHECK (side_a <> side_b),
    constraint match_results_check1 CHECK (winner = side_a OR winner = side_b),
    constraint match_results_check10 CHECK ((status = 'confirmed'::text) = (confirmed_via IS NOT NULL)),
    constraint match_results_check11 CHECK ((status = 'confirmed'::text) = (confirmed_at IS NOT NULL)),
    constraint match_results_check12 CHECK ((status = 'confirmed'::text) = ("position" IS NOT NULL)),
    constraint match_results_check13 CHECK (confirmed_via <> 'deadline'::text OR confirmed_by IS NULL AND confirmed_at = confirm_by),
    constraint match_results_check14 CHECK (confirmed_via <> 'opponent'::text OR reported_side IS NOT NULL),
    constraint match_results_check2 CHECK ((a_wins IS NULL) = (b_wins IS NULL)),
    constraint match_results_check4 CHECK ((reported_side IS NULL) = (confirm_by IS NULL)),
    constraint match_results_check5 CHECK (confirm_by IS NULL OR confirm_by > reported_at),
    constraint match_results_check7 CHECK ((status = 'contested'::text) = (contested_at IS NOT NULL)),
    constraint match_results_check8 CHECK ((contested_at IS NULL) = (contest_comment IS NULL)),
    constraint match_results_check9 CHECK (contested_by IS NULL OR contested_at IS NOT NULL),
    constraint match_results_confirmed_via_check CHECK (confirmed_via = ANY (ARRAY['opponent'::text, 'deadline'::text, 'organizer'::text, 'withdrawal'::text, 'maps'::text])),
    constraint match_results_contest_comment_check CHECK (length(contest_comment) >= 1 AND length(contest_comment) <= 280),
    constraint match_results_decided CHECK (status = 'confirmed'::text),
    constraint match_results_draw CHECK (winner IS NOT NULL OR COALESCE((best_of::integer % 2) = 0 AND a_wins = (best_of / 2) AND b_wins = (best_of / 2), false)),
    constraint match_results_maps_check CHECK (confirmed_via <> 'maps'::text OR a_wins IS NOT NULL AND reported_side IS NULL AND reported_by IS NULL AND confirmed_by IS NULL),
    constraint match_results_match_key_check CHECK (match_key ~ '^(wb|lb|gf|rr|sw|pl)-[1-9][0-9]*-[1-9][0-9]*$'::text),
    constraint match_results_position_check CHECK ("position" >= 1),
    constraint match_results_reported_check CHECK (reported_side IS NOT NULL OR (confirmed_via = ANY (ARRAY['organizer'::text, 'withdrawal'::text, 'maps'::text]))),
    constraint match_results_reported_side_check CHECK (reported_side = ANY (ARRAY['a'::text, 'b'::text])),
    constraint match_results_score_check CHECK (a_wins IS NULL OR winner IS NULL OR LEAST(a_wins, b_wins) >= 0 AND GREATEST(a_wins, b_wins) = (best_of / 2 + 1) AND LEAST(a_wins, b_wins) < (best_of / 2 + 1) AND (a_wins + b_wins) <= best_of AND (winner = side_a) = (a_wins > b_wins)),
    constraint match_results_status_check CHECK (status = ANY (ARRAY['pending'::text, 'contested'::text, 'confirmed'::text])),
    constraint match_results_withdrawal_check CHECK (confirmed_via <> 'withdrawal'::text OR a_wins IS NULL AND reported_side IS NULL AND reported_by IS NULL AND confirmed_by IS NULL)
);

CREATE CONSTRAINT TRIGGER match_results_series AFTER INSERT OR UPDATE ON match_results DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION match_series_changed();
CREATE TRIGGER match_results_withdrawal_loser BEFORE INSERT OR UPDATE ON match_results FOR EACH ROW WHEN (new.confirmed_via = 'withdrawal'::text) EXECUTE FUNCTION match_results_withdrawal_loser();

CREATE OR REPLACE FUNCTION match_results_withdrawal_loser()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if not exists (
        select 1 from teams t
        where t.tournament_id = new.tournament_id
          and t.id = case when new.winner = new.side_a then new.side_b else new.side_a end
          and (t.withdrawn_at is not null
               or not exists (select 1 from participants p
                              join tenant_members m
                                on m.tenant_id = p.tenant_id and m.user_id = p.user_id
                              where p.tournament_id = t.tournament_id and p.team_id = t.id
                                and m.left_at is null)))
    then
        raise exception 'W.O. automático em % sem desistente', new.match_key
            using errcode = 'check_violation', constraint = 'match_results_withdrawal_loser';
    end if;
    return new;
end $function$;
