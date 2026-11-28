import type { ReactNode } from "react";

import { Tile } from "./carbon/tile";
import styles from "./number-tile.module.scss";

type Props = {
  /** O que o número mede ("Séries"). */
  label: ReactNode;
  /** O número, já formatado ("24", "38%", "2–1"). */
  value: ReactNode;
  /** O contexto do número ("3 de 8 séries"), em texto secundário. */
  detail?: ReactNode;
};

/**
 * Um número em destaque (KPI), como os blocos de indicadores do Carbon: o
 * rótulo, o valor grande e o contexto embaixo. Fica num `NumberTiles`, que
 * os põe lado a lado, cada um num `Tile` sobre a página cinza.
 *
 * ```tsx
 * <NumberTiles label="Resumo">
 *   <NumberTile label="Séries" value="24" detail="2 por W.O." />
 *   <NumberTile label="Até a última partida" value="38%" detail="3 de 8 séries" />
 * </NumberTiles>
 * ```
 */
export function NumberTile({ label, value, detail }: Props) {
  return (
    <Tile className={styles.tile}>
      <dt className={styles.label}>{label}</dt>
      <dd className={styles.value}>{value}</dd>
      {detail && <dd className={styles.detail}>{detail}</dd>}
    </Tile>
  );
}

/**
 * Os `NumberTile` lado a lado: quantos couberem (quatro na página larga, dois
 * no celular), numa lista de definições para o leitor de tela.
 */
export function NumberTiles({
  children,
  label,
}: {
  children: ReactNode;
  /** O que os números são, para leitor de tela. */
  label?: string;
}) {
  return (
    <dl className={styles.grid} aria-label={label}>
      {children}
    </dl>
  );
}
