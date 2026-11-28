import { useTranslations } from "next-intl";

import type { components } from "@/shared/api/schema";
import { Stack } from "@/shared/ui/carbon/stack";
import { EmptyState } from "@/shared/ui/empty-state";
import { ChampionStatistics } from "./champion-statistics";
import { MapStatistics } from "./map-statistics";
import { StatisticsSummary } from "./statistics-summary";

type Props = {
  statistics: components["schemas"]["Statistics"];
};

/**
 * As estatísticas da comunidade ou do torneio, do resumo ao detalhe: os
 * números grandes, os mapas e os campeões (só com draft no site). Sem série
 * nem partida, o estado vazio.
 */
export function StatisticsView({ statistics: s }: Props) {
  const t = useTranslations("Statistics");
  if (s.summary.series === 0 && s.summary.games === 0) {
    return <EmptyState>{t("empty")}</EmptyState>;
  }
  return (
    <Stack gap={7}>
      <StatisticsSummary summary={s.summary} />
      {s.maps.length > 0 && <MapStatistics maps={s.maps} />}
      {s.champions.length > 0 && (
        <ChampionStatistics
          champions={s.champions}
          draftSeries={s.summary.champion_draft_series}
        />
      )}
    </Stack>
  );
}
