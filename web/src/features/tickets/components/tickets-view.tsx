import { getTranslations } from "next-intl/server";

import { shownNickname } from "@/features/members/lib/nickname";
import { loadTournament } from "@/features/tournaments/server";
import { apiErrorMessage } from "@/shared/api/errors";
import { PageError } from "@/shared/ui/page-error";
import { TimeAgo } from "@/shared/ui/time-ago";
import { ticketHref } from "../lib/ticket-href";
import { getTickets } from "../server";
import { NewTicketButton } from "./new-ticket-button";
import { type TicketRow, TicketTable } from "./ticket-table";

type Props = { tenant: string; slug: string };

/**
 * A seção Chamados: para quem joga, os que abriu; para a organização, todos,
 * com quem abriu e quem assumiu, filtráveis pelo estado. Abertos primeiro,
 * da última mensagem mais recente (a ordem da API). "Abrir chamado" na barra
 * da tabela, para todos. A linha abre o chamado. Fica em `<Suspense>`.
 */
export async function TicketsView({ tenant, slug }: Props) {
  const [t, tMember, loaded, list] = await Promise.all([
    getTranslations("Tickets"),
    getTranslations("Member"),
    loadTournament(tenant, slug),
    getTickets(tenant, slug),
  ]);
  if (loaded.kind !== "ok") return null;
  if (!list) {
    return (
      <PageError href={`/${tenant}/${slug}`} label={t("title")}>
        {await apiErrorMessage("internal")}
      </PageError>
    );
  }

  const base = `/${tenant}/${slug}`;
  const person = (p: { nickname: string } | null | undefined) =>
    p ? shownNickname(p.nickname, tMember("deletedAccount")) : "";
  const rows: TicketRow[] = list.tickets.map((ticket) => {
    const author = person(ticket.author ?? null) || tMember("deletedAccount");
    return {
      id: String(ticket.number),
      status: ticket.status,
      search: `#${ticket.number} ${ticket.title} ${author}`,
      href: ticketHref(base, ticket.number),
      cells: {
        title: t("rowTitle", { number: ticket.number, title: ticket.title }),
        author,
        status: t(`status.${ticket.status}`),
        assignee: person(ticket.assignee),
        activity: <TimeAgo value={ticket.last_message_at} />,
      },
    };
  });

  return (
    <TicketTable
      organizer={list.organizer}
      rows={rows}
      action={<NewTicketButton tenant={tenant} tournament={slug} />}
    />
  );
}
