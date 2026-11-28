import { getTranslations } from "next-intl/server";

import { StatisticsSkeleton } from "@/features/statistics/components/statistics-skeleton";
import { TabLoading } from "@/shared/ui/skeleton";

/** As estatísticas do torneio carregando (o título é o da página). */
export default async function Loading() {
  const t = await getTranslations("Statistics");
  return (
    <TabLoading label={t("loading")}>
      <StatisticsSkeleton />
    </TabLoading>
  );
}
