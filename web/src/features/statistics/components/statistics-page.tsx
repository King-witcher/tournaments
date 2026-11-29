import { useTranslations } from "next-intl";

import { PendingContent } from "@/features/members/components/pending-content";
import { SearchTransition } from "@/features/members/components/search-transition";
import type { components } from "@/shared/api/schema";
import { Stack } from "@/shared/ui/carbon/stack";
import type { FilterField } from "../lib/filter-fields";
import type { StatisticsQuery } from "../lib/params";
import type { StatisticsScope } from "../lib/scope";
import { StatisticsFilters } from "./statistics-filters";
import { StatisticsQueryProvider } from "./statistics-query-provider";
import { StatisticsSkeleton } from "./statistics-skeleton";
import { StatisticsView } from "./statistics-view";

type Props = {
  /** A página, sem filtro. */
  base: string;
  /** Os filtros que a API aplicou (o inválido fica de fora). */
  query: StatisticsQuery;
  fields: FilterField[];
  statistics: components["schemas"]["Statistics"];
  scope: StatisticsScope;
};

/**
 * A tela das estatísticas, a mesma na comunidade, no torneio e na pessoa: os
 * filtros no topo e, embaixo, as seções, em esqueleto enquanto uma troca de
 * filtro está no ar.
 */
export function StatisticsPage({
  base,
  query,
  fields,
  statistics,
  scope,
}: Props) {
  const t = useTranslations("Statistics");
  const filtered = [
    query.stage,
    query.player,
    query.team,
    query.map,
    query.champion,
  ].some((value) => value !== undefined);
  return (
    <SearchTransition>
      <StatisticsQueryProvider base={base} query={query}>
        <Stack gap={7}>
          <StatisticsFilters fields={fields} />
          <PendingContent
            label={t("loading")}
            fallback={<StatisticsSkeleton filters={0} />}
          >
            <StatisticsView
              statistics={statistics}
              scope={scope}
              filtered={filtered}
            />
          </PendingContent>
        </Stack>
      </StatisticsQueryProvider>
    </SearchTransition>
  );
}
