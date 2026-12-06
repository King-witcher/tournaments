import { getTranslations } from "next-intl/server";

import { StatisticsPage } from "@/features/statistics/components/statistics-page";
import { getTournamentStatistics } from "@/features/statistics/server";
import { apiErrorMessage } from "@/shared/api/errors";
import { EmptyState } from "@/shared/ui/empty-state";
import { Notice } from "@/shared/ui/notice";

type Props = {
  tenant: string;
  slug: string;
  team: number;
};

/**
 * As estatísticas do time na página dele: a tela das estatísticas do torneio
 * com o filtro do time e sem os campos (o resumo, os destaques, os mapas e
 * os campeões dele). Clicar numa barra leva às Estatísticas do torneio com o
 * time e o mapa ou o campeão. Sem mapa nem série decidida do time (a API
 * ignora o filtro), o estado vazio. Fica em `<Suspense>`.
 */
export async function TeamStatistics({ tenant, slug, team }: Props) {
  const [loaded, t] = await Promise.all([
    getTournamentStatistics(tenant, slug, { team }),
    getTranslations("Statistics"),
  ]);
  if (!loaded.ok) {
    return <Notice kind="error">{await apiErrorMessage(loaded.code)}</Notice>;
  }
  const { filters, statistics } = loaded.data;
  if (filters.team !== team) return <EmptyState>{t("empty")}</EmptyState>;
  return (
    <StatisticsPage
      base={`/${tenant}/${slug}/statistics`}
      query={{ team }}
      fields={[]}
      statistics={statistics}
      scope={{ tenant, showTournament: false, focus: true }}
    />
  );
}
