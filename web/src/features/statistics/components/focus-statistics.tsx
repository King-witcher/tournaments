import { useTranslations } from "next-intl";

import type { components } from "@/shared/api/schema";
import { Stack } from "@/shared/ui/carbon/stack";
import { DataTable } from "@/shared/ui/data-table";
import { EmptyState } from "@/shared/ui/empty-state";
import { usePercent } from "../hooks/use-rate";

type Props = {
  statistics: components["schemas"]["FocusStatistics"];
};

/**
 * Os mapas e os campeões de um time ou de uma pessoa, em duas tabelas
 * ordenáveis: partidas, V–D, vitórias, o que o lado dele escolheu e baniu e
 * o que o adversário baniu contra ele (o estudo do adversário). Os campeões
 * só com draft no site. Sem partida nem veto, o estado vazio.
 */
export function FocusStatistics({ statistics: s }: Props) {
  const t = useTranslations("Statistics.focus");
  const percent = usePercent();
  if (s.maps.length === 0 && s.champions.length === 0) {
    return <EmptyState>{t("empty")}</EmptyState>;
  }
  const record = (wins: number, played: number) =>
    t("record", { wins, losses: played - wins });
  // No celular, o V–D resume partidas e vitórias, e os bans ficam à vista.
  const stats = [
    {
      key: "played",
      header: t("played"),
      sortable: true,
      secondary: true,
    },
    { key: "result", header: t("result") },
    {
      key: "winRate",
      header: t("winRate"),
      sortable: true,
      secondary: true,
    },
  ];

  return (
    <Stack gap={6}>
      {s.maps.length > 0 && (
        <DataTable
          title={t("mapsTitle")}
          label={t("mapsTitle")}
          searchable={false}
          paginated={false}
          size="sm"
          columns={[
            { key: "name", header: t("map"), sortable: true },
            ...stats,
            // Na série par não há pick de mapa.
            ...(s.maps.some((m) => m.picked > 0)
              ? [
                  {
                    key: "picked",
                    header: t("picked"),
                    sortable: true,
                    secondary: true,
                  },
                ]
              : []),
            { key: "banned", header: t("banned"), sortable: true },
            {
              key: "bannedAgainst",
              header: t("bannedAgainst"),
              sortable: true,
            },
          ]}
          rows={s.maps.map((m) => ({
            id: m.slug,
            cells: {
              name: m.name,
              played: m.played,
              result: record(m.wins, m.played),
              winRate: percent(m.wins, m.played),
              picked: m.picked,
              banned: m.banned,
              bannedAgainst: m.banned_against,
            },
            sort: {
              name: m.name,
              played: m.played,
              ...(m.played > 0 && { winRate: m.wins / m.played }),
              picked: m.picked,
              banned: m.banned,
              bannedAgainst: m.banned_against,
            },
          }))}
        />
      )}
      {s.champions.length > 0 && (
        <DataTable
          title={t("championsTitle")}
          label={t("championsTitle")}
          searchable={false}
          paginated={false}
          size="sm"
          columns={[
            { key: "name", header: t("champion"), sortable: true },
            ...stats,
            { key: "banned", header: t("banned"), sortable: true },
            {
              key: "bannedAgainst",
              header: t("bannedAgainst"),
              sortable: true,
            },
          ]}
          rows={s.champions.map((c) => ({
            id: c.slug,
            cells: {
              name: c.name,
              played: c.picked,
              result: record(c.wins, c.picked),
              winRate: percent(c.wins, c.picked),
              banned: c.banned,
              bannedAgainst: c.banned_against,
            },
            sort: {
              name: c.name,
              played: c.picked,
              ...(c.picked > 0 && { winRate: c.wins / c.picked }),
              banned: c.banned,
              bannedAgainst: c.banned_against,
            },
          }))}
        />
      )}
    </Stack>
  );
}
