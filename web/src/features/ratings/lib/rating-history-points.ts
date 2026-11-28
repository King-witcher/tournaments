import type { components } from "@/shared/api/schema";

type RatingPoint = components["schemas"]["RatingPoint"];

/** O ajuste manual: não tem resultado nem torneio. */
const isAdjustment = (p: RatingPoint) => p.won == null;

/**
 * O rating por partida: o x é o número da partida (1, 2, 3...), e o ajuste
 * manual fica no x da última partida antes dele (o degrau vertical), ou no 0
 * se vier antes da primeira.
 */
export function pointsByGame(history: RatingPoint[]) {
  let game = 0;
  return history.map((p) => {
    if (!isAdjustment(p)) game += 1;
    return { key: game, value: p.rating };
  });
}

/**
 * O rating por torneio: um ponto por torneio, o rating depois da última
 * partida dele, na ordem dessas partidas (um torneio que volta a ter partida
 * depois de outro passa para depois dele). O ajuste no meio entra no ponto
 * seguinte, que já é o rating depois dele; o ajuste depois da última partida
 * ganha o ponto final `now`. `names` traz o nome de cada slug; sem nome, o
 * slug. Nome repetido leva o slug junto, para não juntar dois pontos.
 */
export function pointsByTournament(
  history: RatingPoint[],
  names: Record<string, string>,
  now: string,
) {
  const last = new Map<string, number>();
  history.forEach((p, i) => {
    if (!isAdjustment(p) && p.tournament) {
      last.delete(p.tournament);
      last.set(p.tournament, i);
    }
  });
  const used = new Set<string>();
  const label = (name: string, slug: string) => {
    const text = used.has(name) ? `${name} (${slug})` : name;
    used.add(text);
    return text;
  };
  const points = [...last].map(([slug, i]) => ({
    key: label(names[slug] ?? slug, slug),
    value: history[i].rating,
  }));
  const end = history.at(-1);
  const lastIndex = Math.max(-1, ...last.values());
  if (end && lastIndex < history.length - 1) {
    points.push({ key: label(now, "now"), value: end.rating });
  }
  return points;
}
