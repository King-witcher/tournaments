import type { ReactNode } from "react";

import styles from "./audit-detail.module.scss";

/**
 * O detalhe de um evento, aberto embaixo da linha: uma linha por mudança
 * ("Início: 20:00 → 21:00") e por detalhe (o motivo do ajuste, a partida,
 * o IP e o aparelho na administração).
 */
export function AuditDetail({
  lines,
}: {
  lines: { key: string; text: ReactNode }[];
}) {
  return (
    <ul className={styles.lines}>
      {lines.map((line) => (
        <li key={line.key}>{line.text}</li>
      ))}
    </ul>
  );
}
