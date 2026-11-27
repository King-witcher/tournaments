import { useTranslations } from "next-intl";

import { shownNickname } from "@/features/members/lib/nickname";
import { ticketHref } from "@/features/tickets/lib/ticket-href";
import type { components } from "@/shared/api/schema";
import { ButtonLink } from "@/shared/ui/button-link";
import { TaskNotice } from "@/shared/ui/task-notice";
import { TimeAgo } from "@/shared/ui/time-ago";
import type { Severity } from "../lib/severity";

/**
 * Um chamado esperando quem vê: sem ninguém assumido ("{autor} abriu o
 * chamado #12") ou assumido por ele com a resposta de quem abriu ("{autor}
 * respondeu no chamado #12", ou "reabriu"). Embaixo, o título do chamado e há quanto tempo;
 * o botão leva ao chamado.
 */
export function TicketNotice({
  kind,
  item,
}: {
  kind: Severity;
  item: components["schemas"]["PendingTicket"];
}) {
  const t = useTranslations("Organizing.tickets");
  const tMember = useTranslations("Member");
  const { tournament } = item;
  const author = shownNickname(item.author ?? "", tMember("deletedAccount"));
  const facts = { author, number: item.number };

  return (
    <TaskNotice
      kind={kind}
      title={
        item.reopened
          ? t("reopened", facts)
          : item.assigned_to_me
            ? t("replied", facts)
            : t("opened", facts)
      }
      meta={
        <>
          {item.title}
          {" · "}
          <TimeAgo value={item.since} />
        </>
      }
      action={
        <ButtonLink
          href={ticketHref(
            `/${tournament.tenant_slug}/${tournament.slug}`,
            item.number,
          )}
          kind="ghost"
          size="sm"
        >
          {t("action")}
        </ButtonLink>
      }
    />
  );
}
