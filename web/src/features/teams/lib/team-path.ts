import { memberPath } from "@/features/members/lib/paths";
import type { components } from "@/shared/api/schema";
import { soloMember } from "./team-name";

/** A página do time no torneio (só nos modos de time). */
export const teamPath = (tenant: string, tournament: string, teamId: number) =>
  `/${tenant}/${tournament}/teams/${teamId}`;

/**
 * Para onde leva o nome de um lado: no duelo, a página da pessoa (nada se
 * ela saiu da comunidade, porque a página não abre mais); nos times, a do
 * time no torneio.
 */
export function teamHref(
  tenant: string,
  tournament: string,
  team: components["schemas"]["Team"],
): string | undefined {
  const solo = soloMember(team);
  if (!team.solo) return teamPath(tenant, tournament, team.id);
  return solo && !solo.left ? memberPath(tenant, solo.user_id) : undefined;
}
