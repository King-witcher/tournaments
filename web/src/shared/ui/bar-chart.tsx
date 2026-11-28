"use client";

import type { BarChartOptions, ScaleTypes } from "@carbon/charts-react";
import dynamic from "next/dynamic";

import { useChartBase } from "@/shared/hooks/use-chart-base";
import { cn } from "@/shared/lib/cn";
import styles from "./bar-chart.module.scss";

/** Uma barra: a série (`group`, a cor), a categoria (`key`, o rótulo) e o valor. */
export type BarChartBar = { group: string; key: string; value: number };

type Props = {
  /**
   * As barras. As categorias saem na ordem em que aparecem na lista, de cima
   * para baixo (mande já ordenada: o ranking); as séries, na ordem em que
   * aparecem, levam as cores da paleta.
   */
  bars: BarChartBar[];
  /** O que o gráfico mostra, para leitor de tela ("Mapas jogados e banidos"). */
  label: string;
  /** O título do eixo do valor ("Séries"). */
  valueTitle: string;
};

/** Até 10, uma marca por inteiro; acima, as do d3, já inteiras. */
const DENSE_TICKS = 10;

/** O gráfico carregando: ocupa o bloco, que já tem a altura das categorias. */
function BarChartLoading() {
  return <div aria-hidden className={styles.skeleton} />;
}

const Canvas = dynamic(() => import("./bar-chart-canvas"), {
  ssr: false,
  loading: BarChartLoading,
});

/** Uma faixa por categoria: dá a altura do bloco, que o gráfico ocupa. */
function Bands({ count }: { count: number }) {
  return Array.from({ length: count }, (_, i) => (
    // biome-ignore lint/suspicious/noArrayIndexKey: faixas iguais, sem identidade.
    <div key={i} aria-hidden className={styles.band} />
  ));
}

/**
 * O gráfico carregando, para o esqueleto da página: com `categories` (o
 * número esperado) e `grouped` (duas séries ou mais), a mesma altura do
 * gráfico; sem eles, a mínima.
 */
export function BarChartSkeleton({
  categories = 0,
  grouped = false,
}: {
  categories?: number;
  grouped?: boolean;
}) {
  return (
    <div className={cn(styles.chart, grouped && styles.grouped)}>
      <Bands count={categories} />
      <div className={styles.canvas}>
        <BarChartLoading />
      </div>
    </div>
  );
}

/**
 * Gráfico de barras horizontais (`GroupedBarChart` do Carbon Charts; com uma
 * série só, `SimpleBarChart`), para comparar categorias de rótulo longo num
 * ranking: cada mapa com "Jogado" e "Banido". As categorias ficam no eixo da
 * esquerda, na ordem da lista (a primeira em cima), e o valor embaixo, a
 * partir do zero; com valores inteiros, só marcas inteiras. A altura cresce
 * com o número de categorias (uma faixa por categoria, com um mínimo), para
 * 20 mapas caberem legíveis; no celular, cabe na largura (o rótulo longo é
 * cortado, com o nome inteiro no tooltip). Legenda com duas séries ou mais
 * (clicar nela esconde uma), sem a barra de ferramentas e sem animação; as
 * cores são as da paleta do pacote, em ordem. Vai dentro de um `Panel`, como
 * o `LineChart`: o mesmo tema, o mesmo carregamento só no navegador e só na
 * página que o usa, com o esqueleto na altura do gráfico.
 *
 * A alternativa em tabela é a da página: ponha o gráfico ao lado da tabela
 * com os mesmos números (ou num `ContentSwitcher`), não no lugar dela.
 *
 * ```tsx
 * <BarChart
 *   label="Mapas jogados e banidos"
 *   valueTitle="Séries"
 *   bars={[
 *     { group: "Jogado", key: "Blood Covenant", value: 12 },
 *     { group: "Banido", key: "Blood Covenant", value: 3 },
 *   ]}
 * />
 * ```
 */
export function BarChart({ bars, label, valueTitle }: Props) {
  const { base, locale } = useChartBase(label);
  const categories = [...new Set(bars.map((bar) => bar.key))];
  const grouped = new Set(bars.map((bar) => bar.group)).size > 1;
  const max = Math.max(0, ...bars.map((bar) => bar.value));
  const integers = bars.every((bar) => Number.isInteger(bar.value));
  const options: BarChartOptions = {
    ...base,
    height: "100%",
    legend: { enabled: grouped },
    axes: {
      left: {
        mapsTo: "key",
        scaleType: "labels" as ScaleTypes,
        // A escala de nomes do eixo vertical vai de baixo para cima: invertida,
        // a primeira categoria fica em cima.
        domain: [...categories].reverse(),
      },
      bottom: {
        mapsTo: "value",
        scaleType: "linear" as ScaleTypes,
        title: valueTitle,
        includeZero: true,
        ...(integers && {
          ticks: {
            ...(max > 0 &&
              max <= DENSE_TICKS && {
                values: Array.from({ length: max + 1 }, (_, i) => i),
              }),
            formatter: (tick: number | Date) =>
              typeof tick === "number" && Number.isInteger(tick)
                ? tick.toLocaleString(locale)
                : "",
          },
        }),
      },
    },
  };
  return (
    <div className={cn(styles.chart, grouped && styles.grouped)}>
      <Bands count={categories.length} />
      <div className={styles.canvas}>
        <Canvas bars={bars} options={options} grouped={grouped} />
      </div>
    </div>
  );
}
