import { getTranslations } from "next-intl/server";

import { shownNickname } from "@/features/members/lib/nickname";
import { apiErrorMessage } from "@/shared/api/errors";
import { Notice } from "@/shared/ui/notice";
import { labelFields, modalityField } from "../lib/filter-fields";
import type { StatisticsQuery } from "../lib/params";
import { getTenantStatistics } from "../server";
import { StatisticsPage } from "./statistics-page";

type Props = {
  tenant: string;
  /** Os filtros do endereço (sem modalidade, a de mais partidas). */
  query: StatisticsQuery;
};

/**
 * As estatísticas da comunidade: a modalidade (com mais de uma; os pools não
 * se misturam), o jogador, o mapa e o campeão, e as dos torneios iniciados
 * na modalidade. Fica em `<Suspense>`.
 */
export async function TenantStatistics({ tenant, query }: Props) {
  const [loaded, t, tMember] = await Promise.all([
    getTenantStatistics(tenant, query),
    getTranslations("Statistics"),
    getTranslations("Member"),
  ]);
  if (!loaded.ok) {
    return <Notice kind="error">{await apiErrorMessage(loaded.code)}</Notice>;
  }
  const { options, filters, statistics } = loaded.data;
  const fields = [
    ...modalityField(options.team_sizes, t),
    ...(options.players.length > 0
      ? [
          {
            param: "player" as const,
            kind: "search" as const,
            label: t("filters.player"),
            options: options.players.map((p) => {
              const name = shownNickname(p.nickname, tMember("deletedAccount"));
              return {
                value: String(p.user_id),
                label:
                  p.active || p.nickname === ""
                    ? name
                    : tMember("left", { name }),
              };
            }),
          },
        ]
      : []),
    ...labelFields(options, t),
  ];
  return (
    <StatisticsPage
      base={`/${tenant}/statistics`}
      query={{
        team_size: filters.team_size ?? undefined,
        player: filters.player ?? undefined,
        map: filters.map ?? undefined,
        champion: filters.champion ?? undefined,
      }}
      fields={fields}
      statistics={statistics}
      scope={{
        tenant,
        showTournament: true,
        focus: filters.player != null,
        map: filters.map ?? undefined,
        champion: filters.champion ?? undefined,
      }}
    />
  );
}
