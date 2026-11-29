import { useTranslations } from "next-intl";

import type { components } from "@/shared/api/schema";
import { Stack } from "@/shared/ui/carbon/stack";
import { EmptyState } from "@/shared/ui/empty-state";
import type { StatisticsScope } from "../lib/scope";
import { ChampionsSection } from "./champions-section";
import { HighlightsSection } from "./highlights-section";
import { MapsSection } from "./maps-section";
import { PlayersSection } from "./players-section";
import { SummarySection } from "./summary-section";

type Props = {
  statistics: components["schemas"]["Statistics"];
  scope: StatisticsScope;
  /** Algum filtro além da modalidade: o vazio diz que é dos filtros. */
  filtered: boolean;
};

/**
 * As estatísticas da comunidade, do torneio ou da pessoa, do resumo ao
 * detalhe: Resumo, Destaques, Mapas, Campeões (só com draft) e Jogadores
 * (sem perspectiva). Seção sem gráfico some; sem série nem partida, o estado
 * vazio.
 */
export function StatisticsView({ statistics: s, scope, filtered }: Props) {
  const t = useTranslations("Statistics");
  if (s.summary.series === 0 && s.summary.games === 0) {
    return (
      <EmptyState>{filtered ? t("emptyFiltered") : t("empty")}</EmptyState>
    );
  }
  return (
    <Stack gap={8}>
      <SummarySection summary={s.summary} champions={s.champions.champions} />
      <HighlightsSection highlights={s.highlights} scope={scope} />
      <MapsSection maps={s.maps} scope={scope} />
      <ChampionsSection champions={s.champions} scope={scope} />
      {!scope.focus && (
        <PlayersSection
          players={s.players}
          duel={s.duel}
          championFiltered={scope.champion !== undefined}
        />
      )}
    </Stack>
  );
}
