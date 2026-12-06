import { getTranslations } from "next-intl/server";
import { cache } from "react";
import { hasStarted, seedingOpen } from "@/features/tournaments/lib/status";
import type { components } from "@/shared/api/schema";
import { serverApi } from "@/shared/api/server";
import { teamName } from "./lib/team-name";

/**
 * Como `useTeamName`, para Server Components assíncronos (que não usam
 * hooks): a função que dá o nome exibido de um time no idioma de quem vê.
 */
export async function getTeamName() {
  const [tTeam, tMember] = await Promise.all([
    getTranslations("Team"),
    getTranslations("Member"),
  ]);
  return (team: components["schemas"]["Team"]) =>
    teamName(team, {
      deleted: tMember("deletedAccount"),
      teamOf: (captain) => tTeam("teamOf", { captain }),
    });
}

/**
 * A formação dos times (os times, os reservas e quem fez check-in), uma
 * busca por requisição: a seção Times, o "Iniciar" e a ordem da chave dividem
 * o resultado. `undefined` se a API falhar. Lê a sessão: quem usa fica em
 * `<Suspense>`.
 */
export const getFormation = cache(async (tenant: string, slug: string) => {
  const api = await serverApi();
  return api
    .GET("/tenants/{slug}/tournaments/{tournament}/teams", {
      params: { path: { slug: tenant, tournament: slug } },
    })
    .then(({ data }) => data)
    .catch(() => undefined);
});

/**
 * Antes de iniciar, os times elegíveis na ordem que vale ao iniciar (seed,
 * depois quem não tem); depois, os da chave, pelo seed. Para o resumo em
 * Inscritos e a seção Ordem da chave; `undefined` se a API falhar. Lê a
 * sessão: quem usa fica em `<Suspense>`.
 */
export const getSeeding = cache(async (tenant: string, slug: string) => {
  const api = await serverApi();
  return api
    .GET("/tenants/{slug}/tournaments/{tournament}/seeding", {
      params: { path: { slug: tenant, tournament: slug } },
    })
    .then(({ data }) => data)
    .catch(() => undefined);
});

/**
 * O resumo da ordem da chave em Inscritos, no duelo, para a organização, até
 * iniciar: uma frase com quantos entram e como está a ordem (fora da revisão,
 * quando ela vale) e se já dá para defini-la. Depois de iniciar, `undefined`:
 * a ordem usada está na lista. Lê a sessão: quem usa fica em `<Suspense>`.
 */
export async function getSeedingSummary(
  tenant: string,
  tournament: components["schemas"]["Tournament"],
): Promise<{ text?: string; editable: boolean } | undefined> {
  if (hasStarted(tournament.status)) return undefined;
  const t = await getTranslations("Participants.seeding");
  const hasCheckIn = tournament.check_in;
  if (!seedingOpen(tournament)) {
    const key = hasCheckIn ? "summary.atCheckIn" : "summary.atRegistration";
    return { text: t(key), editable: false };
  }

  const order = await getSeeding(tenant, tournament.slug);
  if (!order) return { text: t("summary.unavailable"), editable: false };
  if (order.length === 0) {
    // Sem check-in, ninguém elegível é ninguém inscrito: a tabela vazia já diz.
    return { text: hasCheckIn ? t("empty") : undefined, editable: false };
  }
  const count = order.length;
  const entering = t("summary.count", {
    count,
    total: tournament.participants,
  });
  const state = order.every((p) => p.seed == null)
    ? t("summary.random")
    : order.some((p) => p.seed == null)
      ? t("summary.partial")
      : t("summary.set");
  return { text: `${entering} ${state}`, editable: true };
}

/**
 * A página do time: o time, quem já jogou por ele, a situação e as séries;
 * o código do erro da API quando não dá (`team.not_found` também no duelo).
 * Lê a sessão: quem usa fica em `<Suspense>`.
 */
export async function getTeamPage(
  tenant: string,
  slug: string,
  team: number,
): Promise<
  | { ok: true; data: components["schemas"]["TeamPage"] }
  | { ok: false; code: string }
> {
  const api = await serverApi();
  const result = await api
    .GET("/tenants/{slug}/tournaments/{tournament}/teams/{team}", {
      params: { path: { slug: tenant, tournament: slug, team } },
    })
    .catch(() => undefined);
  if (result?.data) return { ok: true, data: result.data };
  return { ok: false, code: result?.error?.error ?? "internal" };
}
