"use client";

import { useTranslations } from "next-intl";

import { useSearchTransition } from "@/features/members/hooks/use-search-transition";
import type { components } from "@/shared/api/schema";
import { DataTable } from "@/shared/ui/data-table";
import { LocalDateTime } from "@/shared/ui/local-date-time";
import { useFeedbackPerson } from "../hooks/use-feedback-person";
import { type FeedbackQuery, feedbackHref } from "../lib/admin-query";

type Props = {
  page: components["schemas"]["FeedbackPage"];
  query: FeedbackQuery;
  /** Quem vê: "Você" na coluna de quem assumiu. */
  me?: number;
};

/**
 * A tabela do feedback: o começo da mensagem (com as imagens), quem mandou,
 * o estado, com quem está, a comunidade da página e quando chegou. A linha
 * abre o detalhe; trocar de página muda o endereço.
 */
export function FeedbackTable({ page, query, me }: Props) {
  const t = useTranslations("Admin.feedback");
  const person = useFeedbackPerson(me);
  const { navigate } = useSearchTransition();

  return (
    <DataTable
      label={t("label")}
      columns={[
        { key: "message", header: t("columns.message") },
        { key: "author", header: t("columns.author"), secondary: true },
        { key: "status", header: t("columns.status") },
        { key: "assignee", header: t("columns.assignee"), secondary: true },
        { key: "community", header: t("columns.community"), secondary: true },
        { key: "when", header: t("columns.when"), secondary: true },
      ]}
      rows={page.items.map((f) => ({
        id: String(f.id),
        href: `/admin/feedback/${f.id}`,
        cells: {
          message:
            f.images > 0
              ? t("excerpt", {
                  text: f.excerpt,
                  images: t("images", { count: f.images }),
                })
              : f.excerpt,
          author: person(f.author),
          status: t(`status.${f.status}`),
          assignee: f.assignee ? person(f.assignee) : t("nobody"),
          community: f.tenant?.name ?? "",
          when: <LocalDateTime value={f.created_at} />,
        },
      }))}
      paging={{
        page: page.page,
        pageSize: page.page_size,
        totalItems: page.total,
        onPageChange: (next) =>
          navigate(feedbackHref({ ...query, page: next })),
      }}
      empty={{ text: t("empty") }}
    />
  );
}
