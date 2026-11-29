"use client";

import { Attachment, TrashCan } from "@carbon/icons-react";
import { useTranslations } from "next-intl";
import { useId, useRef } from "react";

import { Button } from "@/shared/ui/button";
import { InlineLoading } from "@/shared/ui/carbon/inline-loading";
import { ErrorText } from "@/shared/ui/error-text";
import { IconButton } from "@/shared/ui/icon-button";
import type { TicketImages } from "../hooks/use-ticket-images";
import styles from "./ticket-images-field.module.scss";

/**
 * As imagens de uma mensagem: as miniaturas já escolhidas (cada uma com
 * "Remover" e, enquanto vai ao bucket, o indicador), "Anexar imagem" (abre a
 * escolha de arquivo; no celular, também a câmera ou a galeria) e a dica de
 * colar com Ctrl+V, que vale em qualquer campo do formulário (o `onPaste` do
 * hook fica no invólucro dele). Cheio, o botão some. O erro fica embaixo.
 */
export function TicketImagesField({ images }: { images: TicketImages }) {
  const t = useTranslations("Tickets.images");
  const input = useRef<HTMLInputElement>(null);
  const hintId = useId();
  const full = images.images.length >= images.max;

  return (
    <fieldset className={styles.field}>
      <legend className={styles.label}>{t("label")}</legend>
      {images.images.length > 0 && (
        <ul className={styles.list}>
          {images.images.map((image, i) => (
            <li key={image.key} className={styles.item}>
              {/* biome-ignore lint/performance/noImgElement: prévia local (blob:), que o next/image não serve. */}
              <img
                src={image.preview}
                alt={t("preview", { index: i + 1 })}
                className={styles.image}
              />
              <div className={styles.itemActions}>
                {image.id === undefined ? (
                  <InlineLoading
                    description={t("uploading", { index: i + 1 })}
                  />
                ) : (
                  <IconButton
                    size="sm"
                    label={t("remove", { index: i + 1 })}
                    onClick={() => images.remove(image.key)}
                  >
                    <TrashCan />
                  </IconButton>
                )}
              </div>
            </li>
          ))}
        </ul>
      )}
      {!full && (
        <Button
          kind="tertiary"
          size="sm"
          renderIcon={Attachment}
          aria-describedby={hintId}
          onClick={() => input.current?.click()}
        >
          {t("attach")}
        </Button>
      )}
      <input
        ref={input}
        type="file"
        accept="image/*"
        multiple
        hidden
        onChange={(event) => {
          images.add(Array.from(event.target.files ?? []));
          // Escolher o mesmo arquivo de novo dispara outra vez.
          event.target.value = "";
        }}
      />
      <p id={hintId} className={styles.hint}>
        {t("hint", { max: images.max })}
      </p>
      {images.error && <ErrorText>{images.error}</ErrorText>}
    </fieldset>
  );
}
