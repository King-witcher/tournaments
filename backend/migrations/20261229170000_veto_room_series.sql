-- A sala de veto aceita qualquer melhor de N de 1 a 32, pares inclusive, como
-- o round robin do torneio (a série par só tem bans de mapa). O teto é o do
-- pool (32 mapas, `MAX_POOL` na API): o veto precisa de um mapa por partida, e
-- sem veto de mapas vale o mesmo teto.
--
-- O pick de campeão vai para uma partida da série: o teto dela acompanha.
--
-- Dados existentes: 1, 3 e 5 cabem nas regras novas; nada a corrigir.
alter table veto_rooms
    drop constraint veto_rooms_best_of,
    add constraint veto_rooms_best_of check (best_of between 1 and 32);

comment on constraint veto_rooms_best_of on veto_rooms is
    'Melhor de N da sala: de 1 a 32, pares inclusive.';

alter table veto_room_events
    drop constraint veto_room_events_pick_game,
    add constraint veto_room_events_pick_game check (
        (pick_game is not null) = (kind = 'pick' and champion_id is not null)
        and (pick_game is null or pick_game between 1 and 32));

comment on constraint veto_room_events_pick_game on veto_room_events is
    'Só o pick de campeão tem partida, de 1 a 32 (o teto do melhor de N da sala).';
