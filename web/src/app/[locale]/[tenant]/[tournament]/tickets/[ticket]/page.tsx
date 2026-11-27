import { getTranslations } from "next-intl/server";
import { Suspense } from "react";

import { LiveUpdates } from "@/features/realtime/components/live-updates";
import { TicketSkeleton } from "@/features/tickets/components/ticket-skeleton";
import { TicketView } from "@/features/tickets/components/ticket-view";
import { Page } from "@/shared/ui/page";

/**
 * O chamado, fora das seções do torneio (tem cabeçalho próprio, como a
 * série). Recarrega pelo canal da pessoa: os chamados avisam só quem abriu e
 * a organização. Assina também a comunidade, pelo acesso perdido: quem sai ou
 * é removido com o chamado aberto cai no "sem acesso" na hora.
 */
export default async function TicketPage({
  params,
}: PageProps<"/[locale]/[tenant]/[tournament]/tickets/[ticket]">) {
  const t = await getTranslations("Tickets");
  return (
    <Page>
      <Suspense fallback={<TicketSkeleton label={t("loadingTicket")} />}>
        {params.then(({ tenant, tournament, ticket }) => (
          <>
            <LiveUpdates tenant={tenant} me />
            {/* Um número que não é de chamado cai no "não encontrado" (getTicket). */}
            <TicketView
              tenant={tenant}
              slug={tournament}
              number={Number(ticket)}
            />
          </>
        ))}
      </Suspense>
    </Page>
  );
}
