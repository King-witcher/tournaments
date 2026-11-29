import type { components } from "@/shared/api/schema";

/** O que a contagem lê do torneio (`Tournament` ou `TournamentSummary`). */
export type PlayerCounted = Pick<
  components["schemas"]["TournamentSummary"],
  "mode" | "status" | "playing" | "reserves"
>;

/** Os textos traduzidos de que a contagem precisa. */
export type PlayerCountTexts = {
  /** "6 jogando · 2 reservas" (sem reservas, só "6 jogando"). */
  playing: (playing: number, reserves: number) => string;
  /** "6 jogaram". */
  played: (count: number) => string;
};

/**
 * Quantos jogam no TDM depois do início, no lugar de "inscritos/vagas": os
 * reservas que entram depois não ocupam vaga, e quem saiu do torneio ou da
 * comunidade não joga (do usuário, 28/11). Em andamento, quem joga e os
 * reservas; encerrado, quantos jogaram. `null` antes do início e no duelo,
 * que seguem com "inscritos/vagas".
 */
export function playerCount(
  tournament: PlayerCounted,
  texts: PlayerCountTexts,
): string | null {
  if (tournament.mode !== "tdm") return null;
  if (tournament.status === "in_progress") {
    return texts.playing(tournament.playing, tournament.reserves);
  }
  if (tournament.status === "finished") {
    return texts.played(tournament.playing);
  }
  return null;
}
