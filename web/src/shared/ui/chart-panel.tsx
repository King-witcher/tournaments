import { type ReactNode, useId } from "react";

import { cn } from "@/shared/lib/cn";
import styles from "./chart-panel.module.scss";
import { Panel } from "./panel";

type Props = {
  /** A pergunta que o gráfico responde ("Mapas mais banidos"). */
  title: ReactNode;
  /** O recorte que muda a leitura ("Com 5 mapas ou mais"), em texto secundário. */
  subtitle?: ReactNode;
  /**
   * Sem dado para o gráfico: a frase no lugar dele ("Nenhum campeão com 5
   * mapas ou mais."), com o título e o subtítulo à vista. Com ela, `children`
   * não aparece.
   */
  empty?: ReactNode;
  /** O gráfico (`BarChart`, `StackedBarChart`, `DonutChart`, `RateRings`). */
  children?: ReactNode;
  /** Nível do título: 3 (padrão, sob a `Section` da página) ou 2. */
  level?: 2 | 3;
  /** Num `ChartGrid`, ocupa a linha inteira (o ranking de 20 mapas). */
  wide?: boolean;
};

/**
 * A moldura de um gráfico: um `Panel` com o título (`heading-02`), o
 * subtítulo opcional e o gráfico, ou a frase sem dado no lugar dele. Um por
 * pergunta, lado a lado num `ChartGrid`; o título da seção (`Section`, o h2)
 * fica na página, acima da grade. A barra de ferramentas do gráfico
 * ("Mostrar como tabela", exportar) fica no canto de cima dele, embaixo do
 * título.
 *
 * ```tsx
 * <ChartGrid>
 *   <ChartPanel title="Mapas mais banidos">
 *     <BarChart … />
 *   </ChartPanel>
 *   <ChartPanel
 *     title="Vence quem escolhe"
 *     subtitle="Com 5 mapas ou mais"
 *     empty={ranked.length === 0 ? "Nenhum mapa com 5 partidas ou mais." : undefined}
 *   >
 *     <BarChart … percent />
 *   </ChartPanel>
 * </ChartGrid>
 * ```
 */
export function ChartPanel({
  title,
  subtitle,
  empty,
  children,
  level = 3,
  wide = false,
}: Props) {
  const Heading = level === 2 ? "h2" : "h3";
  const id = useId();
  return (
    <div className={cn(styles.item, wide && styles.wide)}>
      <Panel>
        <section aria-labelledby={id} className={styles.frame}>
          <div className={styles.header}>
            <Heading id={id} className={styles.title}>
              {title}
            </Heading>
            {subtitle && <p className={styles.subtitle}>{subtitle}</p>}
          </div>
          {empty ? <p className={styles.empty}>{empty}</p> : children}
        </section>
      </Panel>
    </div>
  );
}
