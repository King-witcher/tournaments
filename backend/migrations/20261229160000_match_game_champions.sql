-- O campeão que de fato jogou um mapa, quando não é o do draft: a correção
-- da organização (um substituto sem a conta de quem saiu, o draft fechado
-- pelo sorteio e o campeão escolhido no jogo).
--
-- Fica à parte do histórico do veto, que não muda (`match_veto_events_guard`)
-- e é refeito pelo replay, que confere os bans: um pick trocado por um
-- campeão banido derrubaria a série, e a regra de não repetição das outras
-- séries mudaria sem ninguém ver. Aqui não se confere ban nem repetição (a
-- correção diz o que aconteceu); quem lê são as estatísticas e a tela do
-- mapa, por cima do pick. Uma linha por lugar do draft: no duelo, o lado
-- (`player_id` nulo); nos times, o jogador da escalação do mapa. Igual ao
-- pick, a API apaga a linha em vez de gravar.
--
-- Mapa anulado (apagado) leva as correções junto; escalação refeita (o mapa
-- passou a ter outros lados) também.
--
-- Dados existentes: tabela nova, nada a corrigir. A chave de
-- `match_game_players` com o lado só existe para a chave estrangeira daqui
-- (o jogador corrigido é do lado dele); a primária já garante que vale.
alter table match_game_players
    add constraint match_game_players_side_key unique (game_id, user_id, side);

comment on constraint match_game_players_side_key on match_game_players is
    'Alvo da chave estrangeira de match_game_champions: o jogador com o lado dele no mapa.';

create table match_game_champions (
    tenant_id bigint not null,
    tournament_id bigint not null,
    game_id bigint not null,
    side text not null check (side in ('a', 'b')),
    player_id bigint,
    champion_id bigint not null references champions (id),
    corrected_by bigint references users (id) on delete set null,
    corrected_at timestamptz not null default now(),
    foreign key (tenant_id, tournament_id)
        references tournaments (tenant_id, id) on delete cascade,
    foreign key (tournament_id, game_id)
        references match_games (tournament_id, id) on delete cascade,
    constraint match_game_champions_player_fkey foreign key (game_id, player_id, side)
        references match_game_players (game_id, user_id, side) on delete cascade
);

comment on table match_game_champions is
    'O campeão jogado num mapa quando não é o do draft, corrigido pela organização; lido por cima do pick nas estatísticas e na tela do mapa.';
comment on column match_game_champions.player_id is
    'Nos times, o jogador (da escalação do mapa); nulo: o duelo, um campeão por lado.';
comment on column match_game_champions.corrected_by is
    'Quem corrigiu; nulo se a conta foi excluída.';
comment on constraint match_game_champions_player_fkey on match_game_champions is
    'O jogador é da escalação do mapa, do lado dele; refeita, a correção sai junto.';

create unique index match_game_champions_side_once on match_game_champions (game_id, side)
    where player_id is null;
create unique index match_game_champions_player_once on match_game_champions (game_id, player_id)
    where player_id is not null;

comment on index match_game_champions_side_once is
    'No duelo, um campeão por lado no mapa.';
comment on index match_game_champions_player_once is
    'Nos times, um campeão por jogador no mapa.';
