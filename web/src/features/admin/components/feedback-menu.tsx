"use client";

import { useTranslations } from "next-intl";

import { useRouter } from "@/i18n/navigation";
import { api } from "@/shared/api/client";
import type { components } from "@/shared/api/schema";
import { useApiAction } from "@/shared/api/use-api-action";
import { ActionWithNote } from "@/shared/ui/action-with-note";
import {
  type OverflowAction,
  OverflowActions,
} from "@/shared/ui/overflow-actions";

type Status = components["schemas"]["FeedbackStatus"];

type Props = { id: number; status: Status };

/**
 * O ⋯ do feedback: trocar o estado à mão (o novo vira visto ao abrir; daqui,
 * arquivar, desarquivar ou marcar como novo de novo) e excluir, com a
 * confirmação. Excluído, volta à lista.
 */
export function FeedbackMenu({ id, status }: Props) {
  const t = useTranslations("Admin.feedback.detail");
  const router = useRouter();
  const { run, pending, error } = useApiAction();
  const path = { params: { path: { id } } };

  const setStatus = (next: Status) => () =>
    run(
      () =>
        api.PUT("/admin/feedback/{id}/status", {
          ...path,
          body: { status: next },
        }),
      () => router.refresh(),
    );

  const items: OverflowAction[] = [
    ...(status === "seen"
      ? [{ label: t("markNew"), onSelect: setStatus("new") }]
      : []),
    status === "archived"
      ? { label: t("unarchive"), onSelect: setStatus("seen") }
      : { label: t("archive"), onSelect: setStatus("archived") },
    {
      label: t("delete"),
      destructive: true,
      confirm: { question: t("deleteQuestion") },
      onSelect: () =>
        run(
          () => api.DELETE("/admin/feedback/{id}", path),
          () => router.replace("/admin/feedback"),
        ),
    },
  ];

  return (
    <ActionWithNote error={error} align="end">
      <OverflowActions items={items} pending={pending} />
    </ActionWithNote>
  );
}
