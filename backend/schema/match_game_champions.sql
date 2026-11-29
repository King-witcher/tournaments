-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

-- O campeão jogado num mapa quando não é o do draft, corrigido pela organização; lido por cima do pick nas estatísticas e na tela do mapa.
create table match_game_champions (
    tenant_id bigint not null,
    tournament_id bigint not null,
    game_id bigint not null,
    side text not null,
    -- Nos times, o jogador (da escalação do mapa); nulo: o duelo, um campeão por lado.
    player_id bigint,
    champion_id bigint not null,
    -- Quem corrigiu; nulo se a conta foi excluída.
    corrected_by bigint,
    corrected_at timestamp with time zone default now() not null,
    constraint match_game_champions_champion_id_fkey FOREIGN KEY (champion_id) REFERENCES champions(id),
    constraint match_game_champions_corrected_by_fkey FOREIGN KEY (corrected_by) REFERENCES users(id) ON DELETE SET NULL,
    -- O jogador é da escalação do mapa, do lado dele; refeita, a correção sai junto.
    constraint match_game_champions_player_fkey FOREIGN KEY (game_id, player_id, side) REFERENCES match_game_players(game_id, user_id, side) ON DELETE CASCADE,
    constraint match_game_champions_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint match_game_champions_tournament_id_game_id_fkey FOREIGN KEY (tournament_id, game_id) REFERENCES match_games(tournament_id, id) ON DELETE CASCADE,
    constraint match_game_champions_side_check CHECK (side = ANY (ARRAY['a'::text, 'b'::text]))
);

-- Nos times, um campeão por jogador no mapa.
CREATE UNIQUE INDEX match_game_champions_player_once ON match_game_champions USING btree (game_id, player_id) WHERE (player_id IS NOT NULL);
-- No duelo, um campeão por lado no mapa.
CREATE UNIQUE INDEX match_game_champions_side_once ON match_game_champions USING btree (game_id, side) WHERE (player_id IS NULL);
