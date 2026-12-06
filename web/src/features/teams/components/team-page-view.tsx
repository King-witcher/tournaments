import { getLocale, getTranslations } from "next-intl/server";
import { Suspense } from "react";

import { LoginPrompt } from "@/features/auth/components/login-prompt";
import { StatisticsSkeleton } from "@/features/statistics/components/statistics-skeleton";
import { positiveParam } from "@/features/statistics/lib/params";
import { ErrorBack } from "@/features/tournaments/components/error-back";
import { localizedName } from "@/features/tournaments/lib/localize";
import { loadTournament } from "@/features/tournaments/server";
import { apiErrorMessage } from "@/shared/api/errors";
import { PageError } from "@/shared/ui/page-error";
import { TabLoading } from "@/shared/ui/skeleton";
import { getTeamPage } from "../server";
import { TeamPageHeader } from "./team-page-header";
import { TeamRoster } from "./team-roster";
import { TeamSeriesTable } from "./team-series-table";
import { TeamStatistics } from "./team-statistics";

type Props = {
  tenant: string;
  slug: string;
  /** O id do time no endereço, ainda como texto. */
  team: string;
};

/**
 * A página do time no torneio (nos modos de time): o cabeçalho com a
 * situação, os jogadores, as séries e, depois da primeira série, as
 * estatísticas do time (as seções delas, Resumo, Destaques, Mapas e
 * Campeões, no mesmo nível das outras). Quem não vê o time (o id que não é do torneio, o
 * duelo) recebe "não encontrado", com a volta à seção Times. Lê a sessão:
 * fica em `<Suspense>`.
 */
export async function TeamPageView({ tenant, slug, team }: Props) {
  const id = positiveParam(team);
  const [t, tTournament, tStatistics, locale, loaded, found] =
    await Promise.all([
      getTranslations("Team.page"),
      getTranslations("Tournament"),
      getTranslations("Statistics"),
      getLocale(),
      loadTournament(tenant, slug),
      id
        ? getTeamPage(tenant, slug, id)
        : ({ ok: false, code: "team.not_found" } as const),
    ]);
  if (loaded.kind === "login") {
    return <LoginPrompt message={tTournament("loginRequired")} />;
  }
  if (loaded.kind === "error") {
    return <ErrorBack tenant={tenant} code={loaded.code} />;
  }
  if (!found.ok) {
    return (
      <PageError href={`/${tenant}/${slug}/teams`} label={t("teams")}>
        {await apiErrorMessage(found.code)}
      </PageError>
    );
  }

  const page = found.data;
  return (
    <>
      <TeamPageHeader
        tenant={tenant}
        slug={slug}
        tournamentName={localizedName(loaded.tournament, locale)}
        page={page}
      />
      <TeamRoster tenant={tenant} page={page} />
      <TeamSeriesTable tenant={tenant} slug={slug} page={page} />
      {page.series.length > 0 && (
        <Suspense
          fallback={
            <TabLoading label={tStatistics("loading")}>
              <StatisticsSkeleton filters={0} />
            </TabLoading>
          }
        >
          <TeamStatistics tenant={tenant} slug={slug} team={page.team.id} />
        </Suspense>
      )}
    </>
  );
}
