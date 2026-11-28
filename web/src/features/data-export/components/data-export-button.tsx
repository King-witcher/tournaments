"use client";

import { Download } from "@carbon/icons-react";
import { useTranslations } from "next-intl";

import { api } from "@/shared/api/client";
import { useApiAction } from "@/shared/api/use-api-action";
import { fileNameOf, saveFile } from "@/shared/lib/save-file";
import { ActionWithNote } from "@/shared/ui/action-with-note";
import { Button } from "@/shared/ui/button";

/** O nome se a resposta não disser (não deveria). */
const FALLBACK_NAME = "telefrag.json";

/**
 * "Baixar meus dados": pede a cópia à API (`GET /me/export`) e entrega o
 * arquivo ao navegador com o nome que ela deu. Por `fetch`, e não por link,
 * para o botão mostrar o andamento e o erro (o limite por hora) embaixo dele.
 */
export function DataExportButton() {
  const t = useTranslations("DataExport");
  const { run, pending, error } = useApiAction();

  function download() {
    let name = FALLBACK_NAME;
    run(
      async () => {
        const result = await api.GET("/me/export", { parseAs: "blob" });
        name = fileNameOf(
          result.response.headers.get("content-disposition"),
          FALLBACK_NAME,
        );
        return result;
      },
      (blob) => saveFile(blob, name),
    );
  }

  return (
    <ActionWithNote error={error}>
      <Button renderIcon={Download} pending={pending} onClick={download}>
        {t("download")}
      </Button>
    </ActionWithNote>
  );
}
