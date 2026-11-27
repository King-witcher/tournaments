import { getTranslations } from "next-intl/server";

import { TicketSkeleton } from "@/features/tickets/components/ticket-skeleton";
import { Page } from "@/shared/ui/page";

/** O chamado carregando. */
export default async function Loading() {
  const t = await getTranslations("Tickets");
  return (
    <Page>
      <TicketSkeleton label={t("loadingTicket")} />
    </Page>
  );
}
