import { type ApiErrorParams, callApi } from "@/shared/api/call";
import { api } from "@/shared/api/client";
import { encodeScreenshot } from "@/shared/lib/encode-screenshot";

/** Erro do navegador, fora da API (o texto fica em `Tickets.images.errors`). */
export type LocalError =
  | "unreadable"
  | "tooLarge"
  | "notImage"
  | "uploadFailed";

export type UploadOutcome =
  | { ok: true; id: number }
  | { ok: false; local: LocalError }
  | { ok: false; code: string; params?: ApiErrorParams };

/**
 * Uma imagem de mensagem: converte no navegador (WebP, até 1920 px, abaixo de
 * `maxBytes`, como o screenshot), pede a URL de upload à API e manda o arquivo
 * direto ao bucket (PUT com o tipo e o `If-None-Match: *` que a URL
 * assinou). Devolve o `id` que vai com a mensagem, que a API confere no
 * bucket ao gravar.
 */
export async function uploadTicketImage(
  where: { tenant: string; tournament: string },
  file: Blob,
  maxBytes: number,
): Promise<UploadOutcome> {
  if (!file.type.startsWith("image/")) return { ok: false, local: "notImage" };
  const encoded = await encodeScreenshot(file, maxBytes);
  if (typeof encoded === "string") return { ok: false, local: encoded };

  const upload = await callApi(
    api.POST("/tenants/{slug}/tournaments/{tournament}/tickets/uploads", {
      params: { path: { slug: where.tenant, tournament: where.tournament } },
      body: { content_type: encoded.type, size: encoded.blob.size },
    }),
  );
  if (!upload.ok) return upload;
  const sent = await fetch(upload.data.url, {
    method: "PUT",
    headers: {
      "Content-Type": upload.data.content_type,
      "If-None-Match": "*",
    },
    body: encoded.blob,
  }).catch(() => undefined);
  if (!sent?.ok) return { ok: false, local: "uploadFailed" };
  return { ok: true, id: upload.data.id };
}
