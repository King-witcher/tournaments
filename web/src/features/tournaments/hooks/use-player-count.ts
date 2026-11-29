import { useTranslations } from "next-intl";

import { type PlayerCounted, playerCount } from "../lib/player-count";

/**
 * `playerCount` com os textos de `Tournament.players`: "6 jogando · 2
 * reservas" no TDM em andamento, "6 jogaram" no encerrado e `null` nos
 * outros casos (quem chama mostra "inscritos/vagas").
 */
export function usePlayerCount() {
  const t = useTranslations("Tournament.players");
  return (tournament: PlayerCounted) =>
    playerCount(tournament, {
      playing: (playing, reserves) => t("playing", { playing, reserves }),
      played: (count) => t("played", { count }),
    });
}
