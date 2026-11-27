"use client";

import { useTranslations } from "next-intl";
import { useState, useTransition } from "react";

import { useRouter } from "@/i18n/navigation";
import { callApi } from "@/shared/api/call";
import { api } from "@/shared/api/client";
import { useApiErrorMessage } from "@/shared/api/use-api-error-message";
import { ActionWithNote } from "@/shared/ui/action-with-note";
import { Button } from "@/shared/ui/button";
import { ConfirmButton } from "@/shared/ui/confirm-button";

type Props = {
  id: number;
  /** Quem vê assumiu. */
  mine: boolean;
  /** O nome de quem assumiu, quando é outra pessoa. */
  holder?: string;
};

/**
 * "Assumir" (o primário) ou "Liberar". A API só deixa um assumir: quem clica
 * depois recebe o nome de quem ganhou, embaixo do botão, e a página recarrega
 * com ele no cabeçalho (o componente fica no mesmo lugar, e o aviso
 * continua). Qualquer superadmin libera, porque quem assumiu pode ter perdido
 * o acesso; o de outra pessoa pede confirmação dizendo de quem é.
 */
export function FeedbackAssignment({ id, mine, holder }: Props) {
  const t = useTranslations("Admin");
  const errorMessage = useApiErrorMessage();
  const router = useRouter();
  const [pending, start] = useTransition();
  const [error, setError] = useState<string>();
  const params = { params: { path: { id } } };

  const act = (release: boolean) =>
    start(async () => {
      const result = await callApi(
        release
          ? api.DELETE("/admin/feedback/{id}/assignment", params)
          : api.POST("/admin/feedback/{id}/assignment", params),
      );
      if (result.ok) {
        setError(undefined);
      } else if (result.code === "feedback.already_assigned") {
        const name = String(result.params?.name ?? "") || t("deletedAccount");
        setError(t("feedback.detail.takenBy", { name }));
      } else {
        setError(errorMessage(result.code, result.params));
      }
      router.refresh();
    });

  if (holder !== undefined) {
    return (
      <ActionWithNote error={error}>
        <ConfirmButton
          kind="secondary"
          destructive={false}
          question={t("feedback.detail.releaseQuestion", { name: holder })}
          pending={pending}
          onConfirm={() => act(true)}
        >
          {t("feedback.detail.release")}
        </ConfirmButton>
      </ActionWithNote>
    );
  }
  return (
    <ActionWithNote error={error}>
      <Button
        kind={mine ? "secondary" : "primary"}
        pending={pending}
        onClick={() => act(mine)}
      >
        {mine ? t("feedback.detail.release") : t("feedback.detail.assign")}
      </Button>
    </ActionWithNote>
  );
}
