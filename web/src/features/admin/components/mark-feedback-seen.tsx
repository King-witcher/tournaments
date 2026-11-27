"use client";

import { useEffect } from "react";

import { useRouter } from "@/i18n/navigation";
import { callApi } from "@/shared/api/call";
import { api } from "@/shared/api/client";

/**
 * Abrir o detalhe de um feedback novo o marca como visto (`POST .../seen`),
 * do navegador e depois de a página chegar: a leitura não tem efeito, e o
 * prefetch de um link não marca nada. Marcado, o cabeçalho recarrega.
 */
export function MarkFeedbackSeen({
  id,
  isNew,
}: {
  id: number;
  isNew: boolean;
}) {
  const router = useRouter();
  useEffect(() => {
    if (!isNew) return;
    callApi(
      api.POST("/admin/feedback/{id}/seen", { params: { path: { id } } }),
    ).then((result) => {
      if (result.ok) router.refresh();
    });
  }, [id, isNew, router]);
  return null;
}
