import { useTranslations } from "next-intl";

import { shownNickname } from "@/features/members/lib/nickname";
import type { components } from "@/shared/api/schema";
import type { ScreenshotTarget } from "../lib/screenshot-target";
import { RemoveScreenshotButton } from "./remove-screenshot-button";
import styles from "./screenshot-thumbnail.module.scss";
import { ScreenshotViewer } from "./screenshot-viewer";

type Props = {
  target: ScreenshotTarget;
  screenshot: components["schemas"]["Screenshot"];
  /** Posição no mapa, a partir de 1 (para o nome acessível). */
  index: number;
  focusId: string;
};

/**
 * Um screenshot: a imagem inteira, na largura da coluna, que amplia num Modal
 * da própria página ao clicar (`ScreenshotViewer`), com quem anexou embaixo e
 * "Remover" para quem pode.
 */
export function ScreenshotThumbnail({
  target,
  screenshot,
  index,
  focusId,
}: Props) {
  const t = useTranslations("Screenshots");
  const tMember = useTranslations("Member");
  const author = screenshot.uploaded_by;
  const name = author
    ? shownNickname(author.nickname, tMember("deletedAccount"))
    : undefined;
  const number = target.number;
  const caption = name ? t("by", { name }) : undefined;

  return (
    <figure className={styles.figure}>
      <ScreenshotViewer
        url={screenshot.url}
        label={
          name
            ? t("open", { index, number, name })
            : t("openNoAuthor", { index, number })
        }
        title={t("title", { index, number })}
        caption={caption}
      />
      {caption && <figcaption className={styles.caption}>{caption}</figcaption>}
      {screenshot.can_remove && (
        <RemoveScreenshotButton
          target={target}
          screenshotId={screenshot.id}
          index={index}
          focusId={focusId}
        />
      )}
    </figure>
  );
}
