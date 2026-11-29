import type { ReactNode } from "react";

import styles from "./chart-grid.module.scss";

/**
 * Os `ChartPanel` de uma seção, dois por linha, que caem para um quando o
 * bloco em volta é estreito (uma coluna da página, o celular): a largura que
 * decide é a do bloco, não a da tela, como no `FormRow`. Os dois de uma
 * linha têm a mesma altura; um `ChartPanel` com `wide` ocupa a linha.
 *
 * ```tsx
 * <Section title="Mapas">
 *   <ChartGrid>
 *     <ChartPanel title="Mais banidos">…</ChartPanel>
 *     <ChartPanel title="Mais escolhidos">…</ChartPanel>
 *   </ChartGrid>
 * </Section>
 * ```
 */
export function ChartGrid({ children }: { children: ReactNode }) {
  return (
    <div className={styles.container}>
      <div className={styles.grid}>{children}</div>
    </div>
  );
}
