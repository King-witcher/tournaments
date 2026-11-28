import { getTranslations } from "next-intl/server";
import { Suspense } from "react";

import { StatisticsSkeleton } from "@/features/statistics/components/statistics-skeleton";
import { TenantStatistics } from "@/features/statistics/components/tenant-statistics";
import { positiveParam } from "@/features/statistics/lib/params";
import { TenantHeader } from "@/features/tenants/components/tenant-header";
import { PageHeaderSkeleton } from "@/shared/ui/skeleton";

/** As Estatísticas da comunidade: o cabeçalho e as de uma modalidade. */
export default async function TenantStatisticsPage({
  params,
  searchParams,
}: PageProps<"/[locale]/[tenant]/statistics">) {
  const t = await getTranslations("Statistics");
  return (
    <>
      <Suspense
        fallback={
          <PageHeaderSkeleton breadcrumb="belowLg" label={t("loading")} />
        }
      >
        {params.then(({ tenant }) => (
          <TenantHeader slug={tenant} title={t("title")} />
        ))}
      </Suspense>
      <Suspense fallback={<StatisticsSkeleton />}>
        {Promise.all([params, searchParams]).then(([{ tenant }, search]) => (
          <TenantStatistics
            tenant={tenant}
            teamSize={positiveParam(search.team_size)}
          />
        ))}
      </Suspense>
    </>
  );
}
