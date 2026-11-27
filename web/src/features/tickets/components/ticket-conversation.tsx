import { useTranslations } from "next-intl";

import type { components } from "@/shared/api/schema";
import { Panel } from "@/shared/ui/panel";
import styles from "./ticket-conversation.module.scss";
import { TicketMessage } from "./ticket-message";

/**
 * A conversa, da descrição (a primeira mensagem) à mais recente, num `Panel`,
 * uma mensagem por item, separadas por linha.
 */
export function TicketConversation({
  messages,
}: {
  messages: components["schemas"]["TicketMessage"][];
}) {
  const t = useTranslations("Tickets");
  return (
    <Panel>
      <ol aria-label={t("conversation")}>
        {messages.map((message) => (
          <li key={message.id} className={styles.item}>
            <TicketMessage message={message} />
          </li>
        ))}
      </ol>
    </Panel>
  );
}
