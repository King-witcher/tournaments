import { getTranslations } from "next-intl/server";

import type { components } from "@/shared/api/schema";
import { Notice } from "@/shared/ui/notice";
import styles from "./feedback-image-list.module.scss";

type Props = {
  images: components["schemas"]["FeedbackImage"][];
  /** Quantas o feedback tem (sem o bucket, `images` vem vazia). */
  count: number;
};

/**
 * As imagens do feedback, na ordem do envio: a miniatura é o link para a
 * imagem em tamanho real, numa aba nova (a URL de leitura assinada).
 */
export async function FeedbackImageList({ images, count }: Props) {
  const t = await getTranslations("Admin.feedback.detail");
  if (images.length === 0) {
    return <Notice kind="info">{t("imagesUnavailable", { count })}</Notice>;
  }
  return (
    <ul className={styles.list}>
      {images.map((image, index) => (
        <li key={image.id}>
          <a
            href={image.url}
            target="_blank"
            rel="noopener noreferrer"
            className={styles.link}
          >
            {/* biome-ignore lint/performance/noImgElement: a URL é assinada e muda a cada hora, como a dos screenshots do placar. */}
            <img
              src={image.url}
              alt={t("openImage", { index: index + 1 })}
              loading="lazy"
              decoding="async"
              className={styles.image}
            />
          </a>
        </li>
      ))}
    </ul>
  );
}
