"use client";

import { useTranslations } from "next-intl";
import { useId } from "react";

import type { OngoingSeries } from "../hooks/use-bell-tasks";
import styles from "./ongoing-section.module.scss";
import { OngoingTile } from "./ongoing-tile";

/**
 * Abaixo das pendências do sininho, as séries de quem vê em andamento que
 * esperam outro (a vez do adversário no veto, os colegas, o capitão): o
 * caminho curto de volta à sala. Não pedem nada, então não contam no número
 * do sino. Nenhuma, nada aparece.
 */
export function OngoingSection({ series }: { series: OngoingSeries[] }) {
  const t = useTranslations("Notifications.bell");
  const titleId = useId();
  if (series.length === 0) return null;
  return (
    <section aria-labelledby={titleId} className={styles.section}>
      <h2 id={titleId} className={styles.title}>
        {t("ongoing")}
      </h2>
      <ul className={styles.list}>
        {series.map((item) => (
          <li key={item.path}>
            <OngoingTile series={item} />
          </li>
        ))}
      </ul>
    </section>
  );
}
