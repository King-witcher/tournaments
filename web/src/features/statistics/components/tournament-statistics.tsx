import { getTranslations } from "next-intl/server";

import { teamName } from "@/features/teams/lib/team-name";
import { apiErrorMessage } from "@/shared/api/errors";
import { Notice } from "@/shared/ui/notice";
import { type FilterField, labelFields } from "../lib/filter-fields";
import type { StatisticsQuery } from "../lib/params";
import { getTournamentStatistics } from "../server";
import { StatisticsPage } from "./statistics-page";

type Props = {
  tenant: string;
  slug: string;
  /** Os filtros do endereço (sem fase, o torneio inteiro). */
  query: StatisticsQuery;
};

/**
 * As estatísticas do torneio, ao vivo e iguais para todos: a fase (com mais
 * de uma jogada; "Todas" é o torneio inteiro), o time (no duelo, o jogador),
 * o mapa e o campeão. Fica em `<Suspense>`.
 */
export async function TournamentStatistics({ tenant, slug, query }: Props) {
  const [loaded, t, tStages, tTeam, tMember] = await Promise.all([
    getTournamentStatistics(tenant, slug, query),
    getTranslations("Statistics"),
    getTranslations("Stages"),
    getTranslations("Team"),
    getTranslations("Member"),
  ]);
  if (!loaded.ok) {
    return <Notice kind="error">{await apiErrorMessage(loaded.code)}</Notice>;
  }
  const { options, filters, statistics } = loaded.data;
  const fields: FilterField[] = [
    ...(options.stages.length > 1
      ? [
          {
            param: "stage" as const,
            kind: "select" as const,
            label: t("filters.stage"),
            options: [
              { value: "", label: t("filters.allStages") },
              ...options.stages.map((n) => ({
                value: String(n),
                label: tStages("stageOption", { number: n }),
              })),
            ],
          },
        ]
      : []),
    ...(options.teams.length > 0
      ? [
          {
            param: "team" as const,
            kind: "search" as const,
            label: statistics.duel ? t("filters.player") : t("filters.team"),
            options: options.teams.map((team) => ({
              value: String(team.id),
              label: teamName(team, {
                deleted: tMember("deletedAccount"),
                teamOf: (captain) => tTeam("teamOf", { captain }),
              }),
            })),
          },
        ]
      : []),
    ...labelFields(options, t),
  ];
  return (
    <StatisticsPage
      base={`/${tenant}/${slug}/statistics`}
      query={{
        stage: filters.stage ?? undefined,
        team: filters.team ?? undefined,
        map: filters.map ?? undefined,
        champion: filters.champion ?? undefined,
      }}
      fields={fields}
      statistics={statistics}
      scope={{
        tenant,
        showTournament: false,
        focus: filters.team != null,
        map: filters.map ?? undefined,
        champion: filters.champion ?? undefined,
      }}
    />
  );
}
