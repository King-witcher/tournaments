import { getLocale, getTranslations } from "next-intl/server";

import { LoginPrompt } from "@/features/auth/components/login-prompt";
import { ErrorBack } from "@/features/tournaments/components/error-back";
import { localizedName } from "@/features/tournaments/lib/localize";
import { loadTournament } from "@/features/tournaments/server";
import { apiErrorMessage } from "@/shared/api/errors";
import { PageError } from "@/shared/ui/page-error";
import { ticketsHref } from "../lib/ticket-href";
import { getTicket, getTicketSettings } from "../server";
import { TicketConversation } from "./ticket-conversation";
import { TicketHeader } from "./ticket-header";
import { TicketReplyForm } from "./ticket-reply-form";

type Props = { tenant: string; slug: string; number: number };

/**
 * A página do chamado: o cabeçalho (título, número, quem abriu e quem
 * assumiu, as ações), a conversa e, aberto, a resposta. Quem não vê o
 * chamado recebe "não encontrado", com a volta à lista. Lê a sessão: fica em
 * `<Suspense>`.
 */
export async function TicketView({ tenant, slug, number }: Props) {
  const [t, tTournament, locale, loaded, found, settings] = await Promise.all([
    getTranslations("Tickets"),
    getTranslations("Tournament"),
    getLocale(),
    loadTournament(tenant, slug),
    getTicket(tenant, slug, number),
    getTicketSettings(),
  ]);
  if (loaded.kind === "login") {
    return <LoginPrompt message={tTournament("loginRequired")} />;
  }
  if (loaded.kind === "error") {
    return <ErrorBack tenant={tenant} code={loaded.code} />;
  }
  const base = `/${tenant}/${slug}`;
  if (found.kind === "error") {
    return (
      <PageError href={ticketsHref(base)} label={t("title")}>
        {await apiErrorMessage(found.code)}
      </PageError>
    );
  }

  const { ticket } = found;
  const images = settings?.images
    ? { max: settings.max_images, maxBytes: settings.max_bytes }
    : null;
  return (
    <>
      <TicketHeader
        tenant={tenant}
        slug={slug}
        tournamentName={localizedName(loaded.tournament, locale)}
        ticket={ticket}
        organizer={loaded.me.role !== "player"}
      />
      <TicketConversation messages={ticket.messages} />
      {ticket.can.reply && (
        <TicketReplyForm
          tenant={tenant}
          tournament={slug}
          number={ticket.number}
          images={images}
        />
      )}
    </>
  );
}
