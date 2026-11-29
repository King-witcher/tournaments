"use client";

import { useState } from "react";

import { PassiveModal } from "@/shared/ui/passive-modal";
import styles from "./screenshot-thumbnail.module.scss";

type Props = {
  url: string;
  /** O nome acessível da miniatura (o que o clique faz). */
  label: string;
  /** O título do Modal ("Captura de tela 1 da partida 2"). */
  title: string;
  /** Quem anexou ("de Fulano"), embaixo da imagem ampliada. */
  caption?: string;
};

/**
 * A captura de tela na largura que couber, inteira (sem cortar), e o clique
 * que a amplia num Modal grande na própria página, sem abrir a URL do bucket.
 * Fecha pelo X, Esc ou clique fora.
 */
export function ScreenshotViewer({ url, label, title, caption }: Props) {
  const [open, setOpen] = useState(false);

  return (
    <>
      <button
        type="button"
        className={styles.button}
        onClick={() => setOpen(true)}
      >
        {/* biome-ignore lint/performance/noImgElement: a URL é assinada e muda a cada hora; o next/image passaria cada screenshot pelo servidor do Next e pediria o domínio do bucket no config. */}
        <img
          src={url}
          alt={label}
          loading="lazy"
          decoding="async"
          className={styles.image}
        />
      </button>
      {open && (
        <PassiveModal title={title} size="lg" onClose={() => setOpen(false)}>
          <figure className={styles.enlarged}>
            {/* biome-ignore lint/performance/noImgElement: a mesma URL assinada da miniatura, já no cache do navegador. */}
            <img src={url} alt="" className={styles.enlargedImage} />
            {caption && (
              <figcaption className={styles.caption}>{caption}</figcaption>
            )}
          </figure>
        </PassiveModal>
      )}
    </>
  );
}
