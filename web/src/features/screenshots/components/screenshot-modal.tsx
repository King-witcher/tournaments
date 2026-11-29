"use client";

import { ChevronLeft, ChevronRight } from "@carbon/icons-react";
import { useTranslations } from "next-intl";
import { useEffect } from "react";

import { useSwipe } from "@/shared/hooks/use-swipe";
import { IconButton } from "@/shared/ui/icon-button";
import { PassiveModal } from "@/shared/ui/passive-modal";
import type { GalleryScreenshot } from "./screenshot-gallery";
import styles from "./screenshot-modal.module.scss";

type Props = {
  screenshots: GalleryScreenshot[];
  /** A que está aberta (posição a partir de 0). */
  index: number;
  number: number;
  /** Anda `by` capturas (dá a volta nas pontas). */
  onStep: (by: number) => void;
  onClose: () => void;
};

/**
 * A captura ampliada num Modal grande, com quem anexou embaixo. Com mais de
 * uma, anterior e próxima ao lado de "2 de 3", as setas do teclado e o
 * deslize no toque passam entre elas, dando a volta nas pontas (nenhum botão
 * trava, e o foco não se perde). Fecha pelo X, Esc ou clique fora.
 */
export function ScreenshotModal({
  screenshots,
  index,
  number,
  onStep,
  onClose,
}: Props) {
  const t = useTranslations("Screenshots");
  const count = screenshots.length;
  const current = screenshots[index];
  const swipe = useSwipe(
    () => onStep(-1),
    () => onStep(1),
  );

  useEffect(() => {
    if (count < 2) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "ArrowLeft") onStep(-1);
      if (event.key === "ArrowRight") onStep(1);
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, [count, onStep]);

  return (
    <PassiveModal
      title={t("title", { index: index + 1, number })}
      size="lg"
      onClose={onClose}
    >
      <div className={styles.content}>
        {/* biome-ignore lint/performance/noImgElement: a mesma URL assinada da miniatura, já no cache do navegador. */}
        <img
          src={current.url}
          alt=""
          className={styles.image}
          {...(count > 1 ? swipe : {})}
        />
        <div className={styles.bar}>
          <p className={styles.caption}>
            {current.author && t("by", { name: current.author })}
          </p>
          {count > 1 && (
            <div className={styles.pager}>
              <IconButton label={t("previous")} onClick={() => onStep(-1)}>
                <ChevronLeft />
              </IconButton>
              <p aria-live="polite">
                {t("position", { index: index + 1, count })}
              </p>
              <IconButton label={t("next")} onClick={() => onStep(1)}>
                <ChevronRight />
              </IconButton>
            </div>
          )}
        </div>
      </div>
    </PassiveModal>
  );
}
