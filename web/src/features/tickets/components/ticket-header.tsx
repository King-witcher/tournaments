import { useTranslations } from "next-intl";

import { shownNickname } from "@/features/members/lib/nickname";
import type { components } from "@/shared/api/schema";
import { PageHeader } from "@/shared/ui/page-header";
import { TICKET_TITLE_ID } from "../lib/focus";
import { ticketsHref } from "../lib/ticket-href";
import { TicketActions } from "./ticket-actions";
import { TicketSeriesLink } from "./ticket-series-link";

type Props = {
  tenant: string;
  slug: string;
  /** Já no idioma de quem vê. */
  tournamentName: string;
  ticket: components["schemas"]["Ticket"];
  /** Quem vê é da organização: o metadado diz também que ninguém assumiu. */
  organizer: boolean;
};

/**
 * O topo do chamado: a trilha (o torneio e Chamados, que o menu lateral
 * lista), o título que quem abriu deu e, no metadado, o número, quem abriu e
 * quem assumiu (para a organização, também que ninguém assumiu) ou, fechado,
 * quem fechou. O estado é texto: o esperado não leva etiqueta. Nas ações, o
 * que quem vê pode fazer; embaixo, para a organização, a série de onde veio.
 */
export function TicketHeader({
  tenant,
  slug,
  tournamentName,
  ticket,
  organizer,
}: Props) {
  const t = useTranslations("Tickets");
  const tMember = useTranslations("Member");
  const base = `/${tenant}/${slug}`;
  const name = (p: { nickname: string } | null | undefined) =>
    p
      ? shownNickname(p.nickname, tMember("deletedAccount"))
      : tMember("deletedAccount");
  const meta = [
    t("number", { number: ticket.number }),
    t("header.author", { name: name(ticket.author) }),
    ticket.status === "closed"
      ? ticket.closed_by
        ? t("header.closedBy", { name: name(ticket.closed_by) })
        : t("header.closed")
      : ticket.assignee
        ? t("header.assignee", { name: name(ticket.assignee) })
        : organizer
          ? t("header.nobody")
          : null,
  ].filter((part) => part !== null);

  return (
    <PageHeader
      breadcrumbs={[
        { href: base, label: tournamentName },
        { href: ticketsHref(base), label: t("title") },
      ]}
      title={
        <span id={TICKET_TITLE_ID} tabIndex={-1}>
          {ticket.title}
        </span>
      }
      meta={meta.join(" · ")}
      actions={
        <TicketActions
          tenant={tenant}
          tournament={slug}
          number={ticket.number}
          can={ticket.can}
        />
      }
    >
      {ticket.series && <TicketSeriesLink base={base} series={ticket.series} />}
    </PageHeader>
  );
}
