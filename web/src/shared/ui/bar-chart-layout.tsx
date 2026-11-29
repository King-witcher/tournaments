import type { ReactNode } from "react";

import { cn } from "@/shared/lib/cn";
import styles from "./bar-chart-layout.module.scss";

/** O que muda a altura do gráfico de barras, além do número de categorias. */
export type BarChartShape = {
  /** Há legenda embaixo (duas séries ou mais). */
  legend?: boolean;
  /** Barras lado a lado em cada categoria (o `GroupedBarChart`). */
  grouped?: boolean;
};

/** O gráfico carregando: ocupa o bloco, que já tem a altura das categorias. */
export function BarChartLoading() {
  return <div aria-hidden className={styles.skeleton} />;
}

/**
 * O bloco do gráfico de barras horizontais (`BarChart`, `StackedBarChart`):
 * uma faixa por categoria dá a altura, e o gráfico (ou o esqueleto) ocupa o
 * bloco por cima delas. `selectable`: as barras com o cursor de clique.
 */
export function BarChartLayout({
  categories,
  legend = false,
  grouped = false,
  selectable = false,
  children,
}: BarChartShape & {
  categories: number;
  selectable?: boolean;
  children: ReactNode;
}) {
  return (
    <div
      data-chart-toolbar=""
      className={cn(
        styles.chart,
        legend && styles.legend,
        grouped && styles.grouped,
        selectable && styles.selectable,
      )}
    >
      {Array.from({ length: categories }, (_, i) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: faixas iguais, sem identidade.
        <div key={i} aria-hidden className={styles.band} />
      ))}
      <div className={styles.canvas}>{children}</div>
    </div>
  );
}
