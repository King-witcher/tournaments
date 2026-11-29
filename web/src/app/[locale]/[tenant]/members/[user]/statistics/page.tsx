import { Suspense } from "react";

import { MemberStatisticsTab } from "@/features/statistics/components/member-statistics-tab";
import { StatisticsSkeleton } from "@/features/statistics/components/statistics-skeleton";
import { parseStatisticsQuery } from "@/features/statistics/lib/params";

/** As estatísticas da pessoa, com a modalidade, o mapa e o campeão no endereço. */
export default function MemberStatisticsPage({
  params,
  searchParams,
}: PageProps<"/[locale]/[tenant]/members/[user]/statistics">) {
  return (
    <Suspense fallback={<StatisticsSkeleton />}>
      {Promise.all([params, searchParams]).then(
        ([{ tenant, user }, search]) => (
          <MemberStatisticsTab
            tenant={tenant}
            user={user}
            query={parseStatisticsQuery(search)}
          />
        ),
      )}
    </Suspense>
  );
}
