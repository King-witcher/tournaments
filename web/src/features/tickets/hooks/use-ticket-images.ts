"use client";

import { useTranslations } from "next-intl";
import { type ClipboardEvent, useEffect, useRef, useState } from "react";

import { useApiErrorMessage } from "@/shared/api/use-api-error-message";
import { uploadTicketImage } from "../lib/upload-ticket-image";

/** Uma imagem escolhida: a prévia local e, enviada ao bucket, o `id` do upload. */
export type PickedImage = {
  key: string;
  /** `URL.createObjectURL` do arquivo escolhido. */
  preview: string;
  /** O `id` do upload; sem ele, ainda está indo ao bucket. */
  id?: number;
};

type Options = {
  tenant: string;
  tournament: string;
  /** Imagens por mensagem e o tamanho de cada uma (`GET /tickets/settings`). */
  max: number;
  maxBytes: number;
};

/**
 * As imagens de uma mensagem antes de enviar: cada uma vai ao bucket assim
 * que entra (escolhida ou colada com Ctrl+V), com a prévia à vista; a que
 * falha sai da lista, com o erro. `ids` são as que já chegaram, na ordem;
 * com `uploading`, o envio da mensagem espera. Também cola com Ctrl+V em
 * qualquer campo do formulário (`onPaste`, no invólucro dele).
 */
export function useTicketImages({
  tenant,
  tournament,
  max,
  maxBytes,
}: Options) {
  const t = useTranslations("Tickets.images.errors");
  const errorMessage = useApiErrorMessage();
  const [images, setImages] = useState<PickedImage[]>([]);
  const [error, setError] = useState<string>();
  const count = useRef(0);
  const previews = useRef(new Set<string>());

  // As prévias saem da memória com o formulário.
  useEffect(() => {
    const urls = previews.current;
    return () => {
      for (const url of urls) URL.revokeObjectURL(url);
    };
  }, []);

  const add = (files: File[]) => {
    const room = max - images.length;
    setError(files.length > room ? t("tooMany", { max }) : undefined);
    for (const file of files.slice(0, Math.max(0, room))) {
      count.current += 1;
      const key = `${count.current}`;
      const preview = URL.createObjectURL(file);
      previews.current.add(preview);
      setImages((list) => [...list, { key, preview }]);
      void uploadTicketImage({ tenant, tournament }, file, maxBytes).then(
        (result) => {
          if (result.ok) {
            setImages((list) =>
              list.map((i) => (i.key === key ? { ...i, id: result.id } : i)),
            );
            return;
          }
          setImages((list) => list.filter((i) => i.key !== key));
          setError(
            "local" in result
              ? t(result.local)
              : errorMessage(result.code, result.params),
          );
        },
      );
    }
  };

  const remove = (key: string) => {
    setImages((list) => list.filter((i) => i.key !== key));
    setError(undefined);
  };

  const onPaste = (event: ClipboardEvent<HTMLElement>) => {
    const files = Array.from(event.clipboardData.files).filter((f) =>
      f.type.startsWith("image/"),
    );
    if (files.length === 0) return;
    event.preventDefault();
    add(files);
  };

  const clear = () => {
    setImages([]);
    setError(undefined);
  };

  return {
    images,
    error,
    max,
    add,
    remove,
    onPaste,
    clear,
    ids: images.flatMap((i) => (i.id === undefined ? [] : [i.id])),
    uploading: images.some((i) => i.id === undefined),
  };
}

export type TicketImages = ReturnType<typeof useTicketImages>;
