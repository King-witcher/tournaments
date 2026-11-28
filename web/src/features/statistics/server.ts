import { serverApi } from "@/shared/api/server";

/** O resultado de uma busca: o dado ou o código do erro. */
type Loaded<T> = { ok: true; data: T } | { ok: false; code: string };

function loaded<T>(
  result: { data?: T; error?: { error: string } } | undefined,
): Loaded<T> {
  if (result?.data) return { ok: true, data: result.data };
  return { ok: false, code: result?.error?.error ?? "internal" };
}

/** As estatísticas da comunidade na modalidade `teamSize` (sem ela, a da API). */
export async function getTenantStatistics(slug: string, teamSize?: number) {
  const api = await serverApi();
  return loaded(
    await api
      .GET("/tenants/{slug}/statistics", {
        params: { path: { slug }, query: { team_size: teamSize } },
      })
      .catch(() => undefined),
  );
}

/** As estatísticas do torneio (da fase `stage`) e, com `team`, as dele. */
export async function getTournamentStatistics(
  slug: string,
  tournament: string,
  stage?: number,
  team?: number,
) {
  const api = await serverApi();
  return loaded(
    await api
      .GET("/tenants/{slug}/tournaments/{tournament}/statistics", {
        params: { path: { slug, tournament }, query: { stage, team } },
      })
      .catch(() => undefined),
  );
}

/** Os mapas e campeões de um membro na modalidade `teamSize`. */
export async function getMemberStatistics(
  slug: string,
  userId: number,
  teamSize?: number,
) {
  const api = await serverApi();
  return loaded(
    await api
      .GET("/tenants/{slug}/members/{user_id}/statistics", {
        params: {
          path: { slug, user_id: userId },
          query: { team_size: teamSize },
        },
      })
      .catch(() => undefined),
  );
}
