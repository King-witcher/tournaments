"use client";

import { useTranslations } from "next-intl";
import { type ReactNode, useState } from "react";

import { useSwipe } from "@/shared/hooks/use-swipe";
import styles from "./screenshot-gallery.module.scss";
import { ScreenshotModal } from "./screenshot-modal";
import { ScreenshotStrip } from "./screenshot-strip";

export type GalleryScreenshot = {
  id: number;
  url: string;
  /** O apelido de quem anexou (já com "conta excluída"), se houver. */
  author?: string;
  /** "Remover", para quem pode (montado no servidor). */
  remove?: ReactNode;
};

type Props = {
  screenshots: GalleryScreenshot[];
  /** A partida, para os nomes. */
  number: number;
};

/**
 * As capturas de uma partida: a escolhida grande, na largura do cartão, com
 * quem anexou e "Remover" embaixo; com mais de uma, as miniaturas de todas
 * logo abaixo (`ScreenshotStrip`), à vista, para ninguém ver só a primeira.
 * No toque, deslizar a grande troca de captura. O clique a amplia num Modal
 * (`ScreenshotModal`) que passa entre elas e devolve a escolhida ao fechar.
 */
export function ScreenshotGallery({ screenshots, number }: Props) {
  const t = useTranslations("Screenshots");
  const [selected, setSelected] = useState(0);
  const [open, setOpen] = useState(false);
  const count = screenshots.length;
  // Removida a última, a escolhida passa para a nova última.
  const index = Math.min(selected, count - 1);
  const current = screenshots[index];
  const step = (by: number) =>
    setSelected((s) => (Math.min(s, count - 1) + by + count) % count);
  const swipe = useSwipe(
    () => step(-1),
    () => step(1),
  );
  const position = { index: index + 1, number };

  return (
    <div className={styles.gallery}>
      <button
        type="button"
        className={styles.main}
        onClick={() => setOpen(true)}
        {...(count > 1 ? swipe : {})}
      >
        {/* biome-ignore lint/performance/noImgElement: a URL é assinada e muda a cada hora; o next/image passaria cada screenshot pelo servidor do Next e pediria o domínio do bucket no config. */}
        <img
          src={current.url}
          alt={
            current.author
              ? t("open", { ...position, name: current.author })
              : t("openNoAuthor", position)
          }
          decoding="async"
          className={styles.image}
        />
      </button>
      {(current.author || current.remove) && (
        <div className={styles.meta}>
          {current.author && (
            <p className={styles.caption}>
              {t("by", { name: current.author })}
            </p>
          )}
          {current.remove}
        </div>
      )}
      {count > 1 && (
        <ScreenshotStrip
          screenshots={screenshots}
          selected={index}
          onSelect={setSelected}
        />
      )}
      {open && (
        <ScreenshotModal
          screenshots={screenshots}
          index={index}
          number={number}
          onStep={step}
          onClose={() => setOpen(false)}
        />
      )}
    </div>
  );
}
