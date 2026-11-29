import type { BarChartBar } from "@/shared/ui/bar-chart";

/**
 * O mínimo de partidas (ou séries) para entrar num ranking por taxa: com
 * menos, um 1 de 1 lidera com 100%. Escrito no subtítulo do gráfico; o anel
 * de uma coisa só (o filtro) mostra qualquer amostra, com ela à vista.
 */
export const MIN_SAMPLE = 5;

/** Os 10 primeiros dos rankings de jogadores. */
export const TOP_PLAYERS = 10;

/** Na rosca dos campeões de um jogador, os 5 mais e "Outros". */
export const TOP_SLICES = 5;

type Named = { name: string };

/**
 * Barras de contagem, da maior para a menor (empate: o nome), sem as zeradas.
 * `limit` corta o ranking.
 */
export function countBars<T extends Named>(
  items: T[],
  group: string,
  value: (item: T) => number,
  limit?: number,
): BarChartBar[] {
  return items
    .map((item) => ({ group, key: item.name, value: value(item) }))
    .filter((bar) => bar.value !== 0)
    .sort((a, b) => b.value - a.value || a.key.localeCompare(b.key))
    .slice(0, limit);
}

/**
 * Barras em porcentagem (`BarChart` com `percent`): `count` de `total` de
 * cada item, da maior taxa para a menor (empate: a maior amostra). Sem
 * `min`, ficam as com alguma ocorrência (o ranking do mais banido não lista
 * quem nunca foi); com `min`, as com amostra de `min` ou mais, também as de
 * 0% (o ranking da taxa de vitória).
 */
export function rateBars<T extends Named>(
  items: T[],
  group: string,
  count: (item: T) => number,
  total: (item: T) => number,
  options: { min?: number; limit?: number } = {},
): BarChartBar[] {
  const { min, limit } = options;
  return items
    .map((item) => ({
      group,
      key: item.name,
      value: count(item),
      total: total(item),
    }))
    .filter((bar) =>
      min === undefined ? bar.value > 0 && bar.total > 0 : bar.total >= min,
    )
    .sort(
      (a, b) =>
        b.value / b.total - a.value / a.total ||
        b.total - a.total ||
        a.key.localeCompare(b.key),
    )
    .slice(0, limit);
}

/**
 * Vitórias e derrotas de cada item, para o `StackedBarChart` (do que mais
 * jogou ao que menos), sem os que não jogaram.
 */
export function outcomeBars<T extends Named>(
  items: T[],
  labels: { wins: string; losses: string },
  wins: (item: T) => number,
  games: (item: T) => number,
): BarChartBar[] {
  return items
    .filter((item) => games(item) > 0)
    .sort((a, b) => games(b) - games(a) || a.name.localeCompare(b.name))
    .flatMap((item) => [
      { group: labels.wins, key: item.name, value: wins(item) },
      { group: labels.losses, key: item.name, value: games(item) - wins(item) },
    ]);
}

/** O slug de cada nome, para o clique numa barra virar o filtro. */
export function slugsByName(items: { name: string; slug: string }[]) {
  return Object.fromEntries(items.map((item) => [item.name, item.slug]));
}
