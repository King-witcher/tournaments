"use client";

import { useTranslations } from "next-intl";
import { Fragment } from "react";

import type { PendingNotice } from "@/features/organizing/lib/pending-notices";
import { TaskNoticeList } from "@/shared/ui/task-notice-list";
import styles from "./pending-section.module.scss";

/**
 * O topo do sininho: o que espera quem vê, os mesmos avisos de "Esperando
 * você" na home, que só saem quando a ação é feita (ler a notificação não
 * tira nada daqui). Embaixo, as notificações, que são o histórico do que
 * aconteceu. Nada esperando, nada aparece.
 */
export function PendingSection({ notices }: { notices: PendingNotice[] }) {
  const t = useTranslations("Notifications.bell");
  if (notices.length === 0) return null;
  return (
    <div className={styles.section}>
      <h2 className={styles.title}>{t("pending")}</h2>
      <TaskNoticeList label={t("pending")} stacked>
        {notices.map(({ key, node }) => (
          <Fragment key={key}>{node}</Fragment>
        ))}
      </TaskNoticeList>
    </div>
  );
}
