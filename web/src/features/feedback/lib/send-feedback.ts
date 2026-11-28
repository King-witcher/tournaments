import { type ApiErrorParams, callApi } from "@/shared/api/call";
import { api } from "@/shared/api/client";
import type { EncodedScreenshot } from "@/shared/lib/encode-screenshot";

export type SendOutcome =
  | { ok: true }
  | { ok: false; local: "uploadFailed" }
  | { ok: false; code: string; params?: ApiErrorParams };

/** Uma imagem a mandar e, se já chegou ao bucket numa tentativa antes, o id do upload. */
export type SendImage = { encoded: EncodedScreenshot; uploadId?: number };

/** O tema que a tela mostra: o escolhido ou, sem escolha, o do sistema. */
function shownTheme(): "light" | "dark" {
  const chosen = document.documentElement.dataset.theme;
  if (chosen === "light" || chosen === "dark") return chosen;
  return window.matchMedia("(prefers-color-scheme: dark)").matches
    ? "dark"
    : "light";
}

/** Sobe uma imagem: a URL assinada e o PUT direto ao bucket. */
async function upload(image: EncodedScreenshot) {
  const asked = await callApi(
    api.POST("/feedback/uploads", {
      body: { content_type: image.type, size: image.blob.size },
    }),
  );
  if (!asked.ok) return asked;
  const sent = await fetch(asked.data.url, {
    method: "PUT",
    headers: { "Content-Type": asked.data.content_type, "If-None-Match": "*" },
    body: image.blob,
  }).catch(() => undefined);
  if (!sent?.ok) return { ok: false as const, local: "uploadFailed" as const };
  return { ok: true as const, id: asked.data.id };
}

/**
 * Manda o feedback: cada imagem que ainda não subiu vai direto ao bucket,
 * pela URL que a API assina (PUT com o tipo e o `If-None-Match: *`), e
 * `onUploaded` guarda o id para uma nova tentativa não subir de novo; depois,
 * o título e os detalhes (vazios vão como `null`), com os ids e o contexto da página (o endereço, a janela e o tema;
 * o navegador a API lê do cabeçalho).
 */
export async function sendFeedback(
  title: string,
  message: string,
  locale: "pt" | "es" | "en",
  images: SendImage[],
  onUploaded: (index: number, uploadId: number) => void,
): Promise<SendOutcome> {
  const ids: number[] = [];
  for (const [index, image] of images.entries()) {
    if (image.uploadId !== undefined) {
      ids.push(image.uploadId);
      continue;
    }
    const result = await upload(image.encoded);
    if (!result.ok) return result;
    onUploaded(index, result.id);
    ids.push(result.id);
  }
  const result = await callApi(
    api.POST("/feedback", {
      body: {
        title: title.trim(),
        message: message.trim() || null,
        path: window.location.pathname,
        locale,
        viewport_width: window.innerWidth,
        viewport_height: window.innerHeight,
        theme: shownTheme(),
        images: ids,
      },
    }),
  );
  return result.ok ? { ok: true } : result;
}
