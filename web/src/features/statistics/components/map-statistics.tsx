import { useLocale, useTranslations } from "next-intl";

import type { components } from "@/shared/api/schema";
import { BarChart } from "@/shared/ui/bar-chart";
import { Stack } from "@/shared/ui/carbon/stack";
import { DataTable } from "@/shared/ui/data-table";
import { Panel } from "@/shared/ui/panel";
import { Section } from "@/shared/ui/section";
import { useRate, useShare } from "../hooks/use-rate";

type Props = {
  maps: components["schemas"]["MapStatistics"][];
};

/**
 * "Mapas": o gráfico de partidas e bans de cada mapa (do mais jogado ao
 * menos, como a API manda), para ver de relance o que se joga e o que se
 * evita, e embaixo a tabela ordenável com todos os números (picks, bans com
 * a taxa, decisivo, a vitória de quem escolheu e os frags). A taxa mostra a
 * amostra ("75% (3 de 4)"): com poucos torneios, ela vale pouco. Sem mapa,
 * quem chama não mostra a seção.
 */
export function MapStatistics({ maps }: Props) {
  const t = useTranslations("Statistics.maps");
  const tStats = useTranslations("Statistics");
  const locale = useLocale();
  const rate = useRate();
  const share = useShare();
  const decimal = (n: number | null | undefined) =>
    n == null
      ? tStats("none")
      : n.toLocaleString(locale, { maximumFractionDigits: 1 });
  const charted = maps.filter((m) => m.played > 0 || m.banned > 0);
  // Coluna que nenhum mapa preenche fica de fora: na série par não há pick
  // nem decisivo, e sem veto não há ban.
  const vetoed = maps.some((m) => m.veto_series > 0);
  const picks = maps.some((m) => m.picked > 0);
  const deciders = maps.some((m) => m.deciders > 0);

  return (
    <Stack gap={5}>
      <Panel>
        <Section
          title={t("title")}
          description={vetoed ? t("description") : undefined}
        >
          <BarChart
            label={t("chart")}
            valueTitle={t("count")}
            bars={charted.flatMap((m) => [
              { group: t("played"), key: m.name, value: m.played },
              ...(vetoed
                ? [{ group: t("banned"), key: m.name, value: m.banned }]
                : []),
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
          { key: "map", header: t("map"), sortable: true },
          { key: "played", header: t("played"), sortable: true },
          ...(picks
            ? [
                {
                  key: "picked",
                  header: t("picked"),
                  sortable: true,
                  secondary: true,
                },
              ]
            : []),
          ...(vetoed
            ? [{ key: "banned", header: t("banned"), sortable: true }]
            : []),
          ...(deciders
            ? [
                {
                  key: "deciders",
                  header: t("deciders"),
                  sortable: true,
                  secondary: true,
                },
              ]
            : []),
          ...(picks
            ? [
                {
                  key: "pickerWins",
                  header: t("pickerWins"),
                  sortable: true,
                  secondary: true,
                },
              ]
            : []),
          {
            key: "avgFrags",
            header: t("avgFrags"),
            sortable: true,
            secondary: true,
          },
          {
            key: "avgMargin",
            header: t("avgMargin"),
            sortable: true,
            secondary: true,
          },
        ]}
        rows={maps.map((m) => ({
          id: m.slug,
          cells: {
            map: m.name,
            played: m.played,
            picked: m.picked,
            banned: share(m.banned, m.veto_series),
            deciders: m.deciders,
            pickerWins: rate(m.picker_wins, m.picker_games),
            avgFrags: decimal(m.avg_frags),
            avgMargin: decimal(m.avg_margin),
          },
          sort: {
            map: m.name,
            played: m.played,
            picked: m.picked,
            banned: m.banned,
            deciders: m.deciders,
            ...(m.picker_games > 0 && {
              pickerWins: m.picker_wins / m.picker_games,
            }),
            ...(m.avg_frags != null && { avgFrags: m.avg_frags }),
            ...(m.avg_margin != null && { avgMargin: m.avg_margin }),
          },
        }))}
      />
    </Stack>
  );
}
