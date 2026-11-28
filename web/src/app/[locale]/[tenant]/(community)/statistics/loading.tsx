import { getTranslations } from "next-intl/server";

import { StatisticsSkeleton } from "@/features/statistics/components/statistics-skeleton";
import { PageHeaderSkeleton } from "@/shared/ui/skeleton";

/** As Estatísticas carregando: o cabeçalho, o resumo, o gráfico e a tabela. */
export default async function Loading() {
  const t = await getTranslations("Statistics");
  return (
    <>
      <PageHeaderSkeleton breadcrumb="belowLg" label={t("loading")} />
      <StatisticsSkeleton />
    </>
  );
}
