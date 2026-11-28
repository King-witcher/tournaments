import { useTranslations } from "next-intl";

import { shownNickname } from "@/features/members/lib/nickname";
import { useTeamName } from "@/features/teams/hooks/use-team-name";
import type { components } from "@/shared/api/schema";
import { LocalDateTime } from "@/shared/ui/local-date-time";
import styles from "./match-event-row.module.scss";

type Props = {
  event: components["schemas"]["MatchEvent"];
  /**
   * No cartão da própria partida: sem "Partida N" e a hora na mesma linha,
   * em texto de apoio (o assunto do cartão é a partida; o evento é rodapé).
   */
  inGame?: boolean;
};

/**
 * Um evento da série: quando, a partida (quando é de uma), quem fez o quê, o
 * resultado que ficou e a nota. No registro da organização (`MatchLog`) e,
 * os de cada partida, no cartão dela (`GameEvents`).
 */
export function MatchEventRow({ event, inGame = false }: Props) {
  const t = useTranslations("Match.history");
  const tGame = useTranslations("Match.games");
  const tMember = useTranslations("Member");
  const teamName = useTeamName();
  const o = event.outcome;
  const actor = shownNickname(
    event.actor?.nickname ?? "",
    tMember("deletedAccount"),
  );
  const kind =
    event.kind === "voided" && !event.actor
      ? t("kinds.voided_auto")
      : t(`kinds.${event.kind}`, { actor: event.actor ? actor : "" });

  let outcome: string | null = null;
  const winner = o?.winner ? teamName(o.winner) : "";
  if (o && !o.winner) {
    // Só a série empatada tem resultado sem vencedor.
    outcome = t("drawn", { maps: o.winner_maps ?? 0 });
  } else if (o && event.game != null) {
    outcome = t("mapWinner", { winner });
  } else if (o?.walkover) {
    outcome = t("walkover", { winner });
  } else if (o) {
    outcome = t("score", {
      winner,
      winnerMaps: o.winner_maps ?? 0,
      loserMaps: o.loser_maps ?? 0,
    });
  }
  const parts = [
    event.game != null && !inGame
      ? tGame("game", { number: event.game })
      : null,
    kind,
    outcome,
  ].filter(Boolean);

  return (
    <li className={inGame ? styles.inGame : styles.event}>
      <span className={styles.time}>
        <LocalDateTime value={event.at} />
      </span>
      <span>{parts.join(" · ")}</span>
      {event.comment && <q className={styles.comment}>{event.comment}</q>}
    </li>
  );
}
