import { Suspense } from "react";

import { MemberStatisticsTab } from "@/features/statistics/components/member-statistics-tab";
import { StatisticsSkeleton } from "@/features/statistics/components/statistics-skeleton";
import { positiveParam } from "@/features/statistics/lib/params";

/** Os mapas e campeões da pessoa, com a modalidade no endereço. */
export default function MemberStatisticsPage({
  params,
  searchParams,
}: PageProps<"/[locale]/[tenant]/members/[user]/statistics">) {
  return (
    <Suspense fallback={<StatisticsSkeleton focus />}>
      {Promise.all([params, searchParams]).then(
        ([{ tenant, user }, search]) => (
          <MemberStatisticsTab
            tenant={tenant}
            user={user}
            teamSize={positiveParam(search.team_size)}
          />
        ),
      )}
    </Suspense>
  );
}
