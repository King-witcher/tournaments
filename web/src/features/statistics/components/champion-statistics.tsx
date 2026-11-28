import { useTranslations } from "next-intl";

import type { components } from "@/shared/api/schema";
import { BarChart } from "@/shared/ui/bar-chart";
import { Stack } from "@/shared/ui/carbon/stack";
import { DataTable } from "@/shared/ui/data-table";
import { Panel } from "@/shared/ui/panel";
import { Section } from "@/shared/ui/section";
import { usePercent, useShare } from "../hooks/use-rate";

type Props = {
  champions: components["schemas"]["ChampionStatistics"][];
  /** As séries com draft: a base da taxa de ban. */
  draftSeries: number;
};

/**
 * "Campeões", no molde de "Mapas": o gráfico de picks e bans e a tabela
 * ordenável (picks, a parte das escolhas, vitórias, cuja amostra são os
 * picks, e bans com a taxa sobre as séries com draft). Só os campeões escolhidos ou banidos;
 * sem nenhum (torneio sem draft no site), quem chama não mostra a seção.
 */
export function ChampionStatistics({ champions, draftSeries }: Props) {
  const t = useTranslations("Statistics.champions");
  const share = useShare();
  const percent = usePercent();
  const totalPicks = champions.reduce((sum, c) => sum + c.picked, 0);

  return (
    <Stack gap={5}>
      <Panel>
        <Section title={t("title")} description={t("description")}>
          <BarChart
            label={t("chart")}
            valueTitle={t("picked")}
            bars={champions.flatMap((c) => [
              { group: t("picked"), key: c.name, value: c.picked },
              { group: t("banned"), key: c.name, value: c.banned },
            ])}
          />
        </Section>
      </Panel>
      <DataTable
        label={t("title")}
        searchable={false}
        paginated={false}
        size="sm"
        columns={[
          { key: "champion", header: t("champion"), sortable: true },
          { key: "picked", header: t("picked"), sortable: true },
          {
            key: "share",
            header: t("share"),
            sortable: true,
            secondary: true,
          },
          {
            key: "wins",
            header: t("wins"),
            sortable: true,
            secondary: true,
          },
          { key: "banned", header: t("banned"), sortable: true },
        ]}
        rows={champions.map((c) => ({
          id: c.slug,
          cells: {
            champion: c.name,
            picked: c.picked,
            share: percent(c.picked, totalPicks),
            // A amostra das vitórias está na coluna Picks.
            wins: percent(c.wins, c.picked),
            banned: share(c.banned, draftSeries),
          },
          sort: {
            champion: c.name,
            picked: c.picked,
            share: c.picked,
            ...(c.picked > 0 && { wins: c.wins / c.picked }),
            banned: c.banned,
          },
        }))}
      />
    </Stack>
  );
}
