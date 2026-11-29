"use client";

import { useTranslations } from "next-intl";

import type { GalleryScreenshot } from "./screenshot-gallery";
import styles from "./screenshot-strip.module.scss";

type Props = {
  screenshots: GalleryScreenshot[];
  /** A que está grande (posição a partir de 0). */
  selected: number;
  onSelect: (index: number) => void;
};

/**
 * As miniaturas de todas as capturas da partida, com o nome de quem anexou
 * embaixo de cada uma: a escolhida tem o contorno de selecionado, e o clique
 * numa a põe grande. Só aparece com mais de uma.
 */
export function ScreenshotStrip({ screenshots, selected, onSelect }: Props) {
  const t = useTranslations("Screenshots");

  return (
    <ul className={styles.strip}>
      {screenshots.map((screenshot, i) => (
        <li key={screenshot.id}>
          <button
            type="button"
            className={styles.thumb}
            aria-pressed={i === selected}
            onClick={() => onSelect(i)}
          >
            {/* biome-ignore lint/performance/noImgElement: a mesma URL assinada da grande. */}
            <img
              src={screenshot.url}
              alt={
                screenshot.author
                  ? t("show", { index: i + 1, name: screenshot.author })
                  : t("showNoAuthor", { index: i + 1 })
              }
              loading="lazy"
              decoding="async"
              className={styles.image}
            />
            {screenshot.author && (
              <span className={styles.name} aria-hidden>
                {screenshot.author}
              </span>
            )}
          </button>
        </li>
      ))}
    </ul>
  );
}
