import { getTranslations } from "next-intl/server";

import { PendingContent } from "@/features/members/components/pending-content";
import { SearchTransition } from "@/features/members/components/search-transition";
import { apiErrorMessage } from "@/shared/api/errors";
import { Stack } from "@/shared/ui/carbon/stack";
import { Notice } from "@/shared/ui/notice";
import { getTenantStatistics } from "../server";
import { StatisticsSkeleton } from "./statistics-skeleton";
import { StatisticsView } from "./statistics-view";
import { TeamSizeSelect } from "./team-size-select";

type Props = {
  tenant: string;
  /** A modalidade do endereço; sem ela, a de mais partidas. */
  teamSize: number | undefined;
};

/**
 * As estatísticas da comunidade: a modalidade (com mais de uma) e, embaixo,
 * as de todos os torneios iniciados nela. Fica em `<Suspense>`.
 */
export async function TenantStatistics({ tenant, teamSize }: Props) {
  const [loaded, t] = await Promise.all([
    getTenantStatistics(tenant, teamSize),
    getTranslations("Statistics"),
  ]);
  if (!loaded.ok) {
    return <Notice kind="error">{await apiErrorMessage(loaded.code)}</Notice>;
  }
  const { team_sizes: sizes, team_size: size, statistics } = loaded.data;
  return (
    <SearchTransition>
      <Stack gap={6}>
        {size != null && sizes.length > 1 && (
          <div>
            <TeamSizeSelect
              base={`/${tenant}/statistics`}
              sizes={sizes}
              value={size}
            />
          </div>
        )}
        <PendingContent label={t("loading")} fallback={<StatisticsSkeleton />}>
          <StatisticsView statistics={statistics} />
        </PendingContent>
      </Stack>
    </SearchTransition>
  );
}
