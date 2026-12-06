import { getTranslations } from "next-intl/server";
import { Suspense } from "react";

import { LiveUpdates } from "@/features/realtime/components/live-updates";
import { TeamPageSkeleton } from "@/features/teams/components/team-page-skeleton";
import { TeamPageView } from "@/features/teams/components/team-page-view";
import { Page } from "@/shared/ui/page";

/**
 * A página do time no torneio, fora das seções (tem cabeçalho próprio, como
 * a série; a seção Times fica em `(tabs)/teams`). Recarrega com o torneio:
 * as séries e a situação mudam com a chave.
 */
export default async function TeamPage({
  params,
}: PageProps<"/[locale]/[tenant]/[tournament]/teams/[team]">) {
  const t = await getTranslations("Team.page");
  return (
    <Page width="wide">
      <Suspense fallback={<TeamPageSkeleton label={t("loading")} />}>
        {params.then(({ tenant, tournament, team }) => (
          <>
            <LiveUpdates tenant={tenant} tournament={tournament} />
            <TeamPageView tenant={tenant} slug={tournament} team={team} />
          </>
        ))}
      </Suspense>
    </Page>
  );
}
