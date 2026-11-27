import { useTranslations } from "next-intl";

import { shownNickname } from "@/features/members/lib/nickname";
import type { components } from "@/shared/api/schema";
import { LocalDateTime } from "@/shared/ui/local-date-time";
import { UserText } from "@/shared/ui/user-text";
import styles from "./ticket-message.module.scss";

/**
 * Uma mensagem da conversa: quem escreveu (com "Organização" ao lado de quem
 * respondeu por ela) e quando, o texto como foi escrito e as imagens, cada
 * miniatura o link para a imagem em tamanho real, numa aba nova (a URL
 * assinada que a API deu).
 */
export function TicketMessage({
  message,
}: {
  message: components["schemas"]["TicketMessage"];
}) {
  const t = useTranslations("Tickets");
  const tMember = useTranslations("Member");
  const name = message.author
    ? shownNickname(message.author.nickname, tMember("deletedAccount"))
    : tMember("deletedAccount");

  return (
    <article className={styles.message}>
      <header className={styles.header}>
        <span className={styles.author}>{name}</span>
        {!message.by_author && (
          <span className={styles.role}>{t("staff")}</span>
        )}
        <span className={styles.time}>
          <LocalDateTime value={message.created_at} />
        </span>
      </header>
      <UserText>{message.body}</UserText>
      {message.images.length > 0 && (
        <ul className={styles.images}>
          {message.images.map((image, i) => (
            <li key={image.id}>
              <a
                href={image.url}
                target="_blank"
                rel="noopener noreferrer"
                className={styles.link}
              >
                {/* biome-ignore lint/performance/noImgElement: a URL é assinada e muda a cada hora; o next/image passaria cada imagem pelo servidor do Next e pediria o domínio do bucket no config. */}
                <img
                  src={image.url}
                  alt={t("openImage", { index: i + 1, name })}
                  loading="lazy"
                  decoding="async"
                  className={styles.image}
                />
              </a>
            </li>
          ))}
        </ul>
      )}
    </article>
  );
}
