import type { components } from "@/shared/api/schema";

type Schemas = components["schemas"];
type BracketMatch = Schemas["BracketMatch"];

/**
 * As partidas decididas em que o vencedor (ou o perdedor) de `matchKey` já
 * jogou: com alguma, a correção que muda o resultado dela é recusada
 * (`match.correction_conflicts`).
 */
export function decidedAfter(
  bracket: Pick<Schemas["TournamentBracket"], "matches">,
  matchKey: string,
): BracketMatch[] {
  return bracket.matches.filter(
    (m) =>
      m.state === "completed" &&
      (m.a.from?.match_key === matchKey || m.b.from?.match_key === matchKey),
  );
}

/**
 * O W.O. da organização faz sentido com o torneio em andamento: na série
 * pronta, que é o caso dele, e, no lugar do resultado, na decidida da fase
 * atual, sem partida decidida depois dela (a API recusaria) e que não acabou
 * em W.O. automático (quem desistiu não volta a jogar). Torneio encerrado,
 * fase anterior já seguida por outra e a série que alimentou outra decidida
 * ficam sem o botão; sem a chave, a decidida também.
 */
export function walkoverAllowed(
  detail: Pick<Schemas["MatchDetail"], "can_manage" | "status" | "stage"> & {
    summary: Pick<BracketMatch, "key" | "state" | "result">;
  },
  bracket: Pick<Schemas["TournamentBracket"], "matches"> | null,
  currentStage: number,
): boolean {
  if (!detail.can_manage || detail.status !== "in_progress") return false;
  const s = detail.summary;
  if (s.state === "ready") return true;
  if (s.state !== "completed" || !bracket) return false;
  return (
    detail.stage === currentStage &&
    s.result?.confirmed_via !== "withdrawal" &&
    decidedAfter(bracket, s.key).length === 0
  );
}
