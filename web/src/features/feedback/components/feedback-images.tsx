"use client";

import { Attachment, Screen, TrashCan } from "@carbon/icons-react";
import { useTranslations } from "next-intl";
import { useRef } from "react";

import { ActionWithNote } from "@/shared/ui/action-with-note";
import { Button } from "@/shared/ui/button";
import { FormGroup } from "@/shared/ui/carbon/form";
import { IconButton } from "@/shared/ui/icon-button";
import styles from "./feedback-images.module.scss";

export type FeedbackImage = { id: number; url: string };

type Props = {
  images: FeedbackImage[];
  max: number;
  /** O navegador captura a tela (no computador): o botão e a dica de colar. */
  canCapture: boolean;
  /** Os limites ainda não chegaram. */
  waiting: boolean;
  /** Uma imagem está sendo convertida. */
  pending: boolean;
  error?: string;
  onCapture: () => void;
  onFiles: (files: File[]) => void;
  onRemove: (id: number) => void;
};

/**
 * As imagens do feedback: "Capturar esta tela" (só onde o navegador deixa),
 * "Anexar imagem" (um ou mais arquivos) e, embaixo, as miniaturas, cada uma
 * com o botão de remover. Colar fica a cargo do Modal inteiro. Cheio, os
 * botões travam com o motivo embaixo.
 */
export function FeedbackImages({
  images,
  max,
  canCapture,
  waiting,
  pending,
  error,
  onCapture,
  onFiles,
  onRemove,
}: Props) {
  const t = useTranslations("Feedback");
  const input = useRef<HTMLInputElement>(null);
  const full = images.length >= max;
  const blocked = full || waiting;

  return (
    <FormGroup legendText={t("images", { count: images.length, max })}>
      <ActionWithNote
        note={full ? t("errors.full", { max }) : undefined}
        error={error}
      >
        <div className={styles.actions}>
          {canCapture && (
            <Button
              kind="tertiary"
              size="sm"
              renderIcon={Screen}
              disabled={blocked}
              pending={pending}
              onClick={onCapture}
            >
              {t("capture")}
            </Button>
          )}
          <Button
            kind="tertiary"
            size="sm"
            renderIcon={Attachment}
            disabled={blocked}
            pending={pending && !canCapture}
            onClick={() => input.current?.click()}
          >
            {t("attach")}
          </Button>
        </div>
      </ActionWithNote>
      <input
        ref={input}
        type="file"
        accept="image/*"
        multiple
        hidden
        onChange={(event) => {
          onFiles(Array.from(event.target.files ?? []));
          // O mesmo arquivo de novo (depois de remover) dispara outra vez.
          event.target.value = "";
        }}
      />
      {canCapture && <p className={styles.hint}>{t("pasteHint")}</p>}
      {images.length > 0 && (
        <ul className={styles.thumbnails}>
          {images.map((image, index) => (
            <li key={image.id} className={styles.thumbnail}>
              {/* biome-ignore lint/performance/noImgElement: endereço local (blob:) da imagem ainda não enviada. */}
              <img
                src={image.url}
                alt={t("image", { index: index + 1 })}
                className={styles.image}
              />
              <IconButton
                label={t("remove", { index: index + 1 })}
                size="sm"
                onClick={() => onRemove(image.id)}
              >
                <TrashCan />
              </IconButton>
            </li>
          ))}
        </ul>
      )}
    </FormGroup>
  );
}
