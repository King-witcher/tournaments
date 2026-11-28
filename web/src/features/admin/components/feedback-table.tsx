"use client";

import { Checkmark } from "@carbon/icons-react";
import { useTranslations } from "next-intl";

import { useSearchTransition } from "@/features/members/hooks/use-search-transition";
import type { components } from "@/shared/api/schema";
import { ActionWithNote } from "@/shared/ui/action-with-note";
import { DataTable } from "@/shared/ui/data-table";
import { IconButton } from "@/shared/ui/icon-button";
import { LocalDate } from "@/shared/ui/local-date";
import { OverflowActions } from "@/shared/ui/overflow-actions";
import { useFeedbackActions } from "../hooks/use-feedback-actions";
import { useFeedbackPerson } from "../hooks/use-feedback-person";
import { type FeedbackQuery, feedbackHref } from "../lib/admin-query";
import { FeedbackAssigneeButton } from "./feedback-assignee-button";
import styles from "./feedback-table.module.scss";

type Props = {
  page: components["schemas"]["FeedbackPage"];
  query: FeedbackQuery;
  /** Quem vê: "Você" na coluna de quem assumiu. */
  me?: number;
};

/**
 * A tabela do feedback: o título (com as imagens), quem mandou, o estado, com
 * quem está (o avatar, que assume ou libera no clique) e o dia em que chegou.
 * A linha abre o detalhe; na célula de ações, "Marcar como resolvido" (só
 * ícone, enquanto não está resolvido) e o ⋯, com as mesmas ações do clique
 * direito na linha. Cada ação recarrega a lista; trocar de página muda o
 * endereço.
 */
export function FeedbackTable({ page, query, me }: Props) {
  const t = useTranslations("Admin.feedback");
  const person = useFeedbackPerson(me);
  const actions = useFeedbackActions({ me });
  const { navigate } = useSearchTransition();

  return (
    <DataTable
      label={t("label")}
      columns={[
        { key: "title", header: t("columns.title") },
        { key: "author", header: t("columns.author"), secondary: true },
        { key: "status", header: t("columns.status") },
        { key: "assignee", header: t("columns.assignee"), secondary: true },
        { key: "when", header: t("columns.when"), secondary: true },
      ]}
      rows={page.items.map((f) => {
        const assignKey = f.assignee ? "release" : "assign";
        const { pending, error } = actions.stateOf(f.id);
        const items = actions.items(f);
        return {
          id: String(f.id),
          href: `/admin/feedback/${f.id}`,
          cells: {
            title:
              f.images > 0
                ? t("excerpt", {
                    text: f.title,
                    images: t("images", { count: f.images }),
                  })
                : f.title,
            author: person(f.author),
            status: t(`status.${f.status}`),
            assignee: (
              <FeedbackAssigneeButton
                feedback={f}
                me={me}
                action={actions.assignment(f)}
                {...actions.buttonFor(f.id, assignKey)}
              />
            ),
            when: (
              <span className={styles.when}>
                <LocalDate value={f.created_at} compact />
              </span>
            ),
          },
          actions: (
            <ActionWithNote error={error} align="end">
              <span className={styles.actions}>
                {f.status !== "resolved" && (
                  <IconButton
                    label={t("detail.resolve")}
                    tooltipPassThrough
                    size="sm"
                    onClick={() => actions.act(f, "resolve")}
                    {...actions.buttonFor(f.id, "resolve")}
                  >
                    <Checkmark />
                  </IconButton>
                )}
                <OverflowActions items={items} pending={pending} size="sm" />
              </span>
            </ActionWithNote>
          ),
          contextMenu: { label: t("rowMenu"), items },
        };
      })}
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
