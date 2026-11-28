"use client";

import { Download } from "@carbon/icons-react";
import { useTranslations } from "next-intl";

import { api } from "@/shared/api/client";
import { useApiAction } from "@/shared/api/use-api-action";
import { fileNameOf, saveFile } from "@/shared/lib/save-file";
import { ActionWithNote } from "@/shared/ui/action-with-note";
import { Button } from "@/shared/ui/button";

/** O nome se a resposta não disser (não deveria). */
const FALLBACK_NAME = "telefrag.zip";

/**
 * "Baixar meus dados": pede a cópia à API (`GET /me/export`, um ZIP) e
 * entrega o arquivo ao navegador com o nome que ela deu. Por `fetch`, e não
 * por um link para a API, para o botão mostrar o andamento e o erro embaixo
 * dele (o limite por hora, o site ocupado, o download que caiu no meio): numa
 * navegação direta, o erro apareceria como o JSON cru da API. O custo é o
 * arquivo passar pela memória do navegador, e ele tem teto (300 MB de
 * imagens; o comum são poucos MB).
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
