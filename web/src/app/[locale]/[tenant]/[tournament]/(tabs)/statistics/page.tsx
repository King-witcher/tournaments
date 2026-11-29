import { getTranslations } from "next-intl/server";
import { Suspense } from "react";

import { StatisticsSkeleton } from "@/features/statistics/components/statistics-skeleton";
import { TournamentStatistics } from "@/features/statistics/components/tournament-statistics";
import { parseStatisticsQuery } from "@/features/statistics/lib/params";
import { TabLoading } from "@/shared/ui/skeleton";

/**
 * As Estatísticas do torneio (o cabeçalho vem do `layout.tsx` das seções),
 * com os filtros no endereço.
 */
export default async function TournamentStatisticsPage({
  params,
  searchParams,
}: PageProps<"/[locale]/[tenant]/[tournament]/statistics">) {
  const t = await getTranslations("Statistics");
  return (
    <Suspense
      fallback={
        <TabLoading label={t("loading")}>
          <StatisticsSkeleton />
        </TabLoading>
      }
    >
      {Promise.all([params, searchParams]).then(
        ([{ tenant, tournament }, query]) => (
          <TournamentStatistics
            tenant={tenant}
            slug={tournament}
            query={parseStatisticsQuery(query)}
          />
        ),
      )}
    </Suspense>
  );
}
