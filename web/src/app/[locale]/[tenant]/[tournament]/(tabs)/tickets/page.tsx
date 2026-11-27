import { getTranslations } from "next-intl/server";
import { Suspense } from "react";

import { LiveUpdates } from "@/features/realtime/components/live-updates";
import { TicketsView } from "@/features/tickets/components/tickets-view";
import { TabLoading, TableSkeleton } from "@/shared/ui/skeleton";

/**
 * A seção Chamados. Além do torneio (no layout), recarrega pelo canal da
 * pessoa: os chamados avisam só quem abriu e a organização.
 */
export default async function TicketsPage({
  params,
}: PageProps<"/[locale]/[tenant]/[tournament]/tickets">) {
  const t = await getTranslations("Tickets");
  return (
    <>
      <LiveUpdates me />
      <Suspense
        fallback={
          <TabLoading label={t("loading")}>
            <TableSkeleton columns={5} />
          </TabLoading>
        }
      >
        {params.then(({ tenant, tournament }) => (
          <TicketsView tenant={tenant} slug={tournament} />
        ))}
      </Suspense>
    </>
  );
}
