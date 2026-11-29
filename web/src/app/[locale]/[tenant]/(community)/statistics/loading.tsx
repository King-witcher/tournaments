import { getTranslations } from "next-intl/server";

import { StatisticsSkeleton } from "@/features/statistics/components/statistics-skeleton";
import { PageHeaderSkeleton } from "@/shared/ui/skeleton";

/** As Estatísticas carregando: o cabeçalho, os filtros, o resumo e os gráficos. */
export default async function Loading() {
  const t = await getTranslations("Statistics");
  return (
    <>
      <PageHeaderSkeleton breadcrumb="belowLg" label={t("loading")} />
      <StatisticsSkeleton />
    </>
  );
}
