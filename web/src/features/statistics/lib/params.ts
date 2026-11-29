/** Um inteiro positivo do endereço (`?team_size=2`); qualquer outra coisa, nada. */
export function positiveParam(
  value: string | string[] | undefined,
): number | undefined {
  if (typeof value !== "string" || !/^[1-9][0-9]{0,8}$/.test(value)) {
    return undefined;
  }
  return Number(value);
}

/** Um slug do endereço (`?map=blood-covenant`); qualquer outra coisa, nada. */
export function slugParam(
  value: string | string[] | undefined,
): string | undefined {
  if (typeof value !== "string" || !/^[a-z0-9][a-z0-9-]{0,63}$/.test(value)) {
    return undefined;
  }
  return value;
}

/**
 * Os filtros das estatísticas como ficam no endereço: a modalidade (comunidade
 * e pessoa) ou a fase (torneio), o jogador (comunidade) ou o time (torneio),
 * o mapa e o campeão.
 */
export type StatisticsQuery = {
  team_size?: number;
  stage?: number;
  player?: number;
  team?: number;
  map?: string;
  champion?: string;
};

/** Os filtros que "Limpar filtros" tira (a modalidade é o pool, não um filtro). */
export const CLEARABLE = [
  "stage",
  "player",
  "team",
  "map",
  "champion",
] as const;

/** Os filtros do endereço; o que não vale fica de fora (a API ignora o resto). */
export function parseStatisticsQuery(
  search: Record<string, string | string[] | undefined>,
): StatisticsQuery {
  return {
    team_size: positiveParam(search.team_size),
    stage: positiveParam(search.stage),
    player: positiveParam(search.player),
    team: positiveParam(search.team),
    map: slugParam(search.map),
    champion: slugParam(search.champion),
  };
}

/** O endereço `base` com os filtros, sem os vazios, numa ordem fixa. */
export function statisticsHref(base: string, query: StatisticsQuery) {
  const params = new URLSearchParams();
  for (const key of [
    "team_size",
    "stage",
    "player",
    "team",
    "map",
    "champion",
  ] as const) {
    const value = query[key];
    if (value !== undefined) params.set(key, String(value));
  }
  const search = params.toString();
  return search ? `${base}?${search}` : base;
}
