import { serverApi } from "@/shared/api/server";
import type { StatisticsQuery } from "./lib/params";

/** O resultado de uma busca: o dado ou o código do erro. */
type Loaded<T> = { ok: true; data: T } | { ok: false; code: string };

function loaded<T>(
  result: { data?: T; error?: { error: string } } | undefined,
): Loaded<T> {
  if (result?.data) return { ok: true, data: result.data };
  return { ok: false, code: result?.error?.error ?? "internal" };
}

/** As estatísticas da comunidade com os filtros (sem modalidade, a da API). */
export async function getTenantStatistics(slug: string, q: StatisticsQuery) {
  const api = await serverApi();
  return loaded(
    await api
      .GET("/tenants/{slug}/statistics", {
        params: {
          path: { slug },
          query: {
            team_size: q.team_size,
            player: q.player,
            map: q.map,
            champion: q.champion,
          },
        },
      })
      .catch(() => undefined),
  );
}

/** As estatísticas do torneio com os filtros (sem fase, o torneio inteiro). */
export async function getTournamentStatistics(
  slug: string,
  tournament: string,
  q: StatisticsQuery,
) {
  const api = await serverApi();
  return loaded(
    await api
      .GET("/tenants/{slug}/tournaments/{tournament}/statistics", {
        params: {
          path: { slug, tournament },
          query: {
            stage: q.stage,
            team: q.team,
            map: q.map,
            champion: q.champion,
          },
        },
      })
      .catch(() => undefined),
  );
}

/** As estatísticas de um membro, com a modalidade, o mapa e o campeão. */
export async function getMemberStatistics(
  slug: string,
  userId: number,
  q: StatisticsQuery,
) {
  const api = await serverApi();
  return loaded(
    await api
      .GET("/tenants/{slug}/members/{user_id}/statistics", {
        params: {
          path: { slug, user_id: userId },
          query: { team_size: q.team_size, map: q.map, champion: q.champion },
        },
      })
      .catch(() => undefined),
  );
}
