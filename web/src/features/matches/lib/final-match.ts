import type { components } from "@/shared/api/schema";

type Schemas = components["schemas"];
type Match = Schemas["BracketMatch"];

/**
 * A série que decidiu o 1º lugar, quando a fase tem uma: na eliminação, a
 * última rodada jogada da grande final (o reset, se houve) ou, sem ela, a
 * final da chave principal; na disputa de posições, a do 1º lugar. No round
 * robin e no suíço, ninguém joga uma final: nada.
 */
export function finalMatch(
  bracket: Schemas["TournamentBracket"],
): Match | undefined {
  const done = bracket.matches.filter(
    (m) => m.state === "completed" && m.result,
  );
  const last = (part: Schemas["BracketPart"]) =>
    done
      .filter((m) => m.part === part)
      .reduce<Match | undefined>(
        (best, m) => (!best || m.round > best.round ? m : best),
        undefined,
      );
  if (bracket.format.format === "placement") {
    return done.find((m) => m.part === "placement" && m.index === 1);
  }
  if (bracket.format.format === "elimination") {
    return last("grand_final") ?? last("winners");
  }
  return undefined;
}
