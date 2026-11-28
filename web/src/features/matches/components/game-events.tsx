"use client";

import { useLiveMatch } from "../hooks/use-live-match";
import styles from "./game-events.module.scss";
import { MatchEventRow } from "./match-event-row";

/**
 * O rodapé do cartão de uma partida: o que aconteceu nela (enviou, confirmou,
 * contestou, a organização lançou, corrigiu ou anulou), com quem, quando e a
 * nota, do mais antigo, pela série mais nova da tela. Sem evento, nada.
 */
export function GameEvents({ number }: { number: number }) {
  const { detail } = useLiveMatch();
  const events = detail.history
    .map((event, index) => ({ event, index }))
    .filter(({ event }) => event.game === number);
  if (events.length === 0) return null;
  return (
    <ol className={styles.events}>
      {events.map(({ event, index }) => (
        // Os eventos não mudam de ordem nem somem: o índice é estável.
        <MatchEventRow key={index} event={event} inGame />
      ))}
    </ol>
  );
}
