"use client";

import type { LineChartOptions, ScaleTypes } from "@carbon/charts-react";
import dynamic from "next/dynamic";
import { useTranslations } from "next-intl";

import { useChartBase } from "@/shared/hooks/use-chart-base";
import styles from "./line-chart.module.scss";

type Point = {
  /** O nome da série; com uma série só, o que o valor é ("Rating"). */
  group: string;
  value: number;
};

/** Um ponto no eixo do tempo: a data (ISO) e o valor. */
export type LineChartTimePoint = Point & { date: string };
/** Um ponto no eixo de contagem: o número inteiro (a rodada, o mapa 3). */
export type LineChartIndexPoint = Point & { key: number };
/** Um ponto no eixo de nomes: a categoria, na ordem da lista. */
export type LineChartLabelPoint = Point & { key: string };
/** Um ponto da série: `date` no eixo do tempo, `key` nos outros. */
export type LineChartPoint =
  | LineChartTimePoint
  | LineChartIndexPoint
  | LineChartLabelPoint;

/** O que o eixo X é: o tempo (o padrão), uma contagem ou nomes, com o título. */
export type LineChartAxis =
  | { kind: "time" }
  | { kind: "index"; title: string }
  | { kind: "labels"; title: string };

type Props = {
  /** O que o gráfico mostra, para leitor de tela ("Rating ao longo do tempo"). */
  label: string;
  /** O título do eixo do valor ("Rating"). */
  valueTitle: string;
} & (
  | { axis?: { kind: "time" }; points: LineChartTimePoint[] }
  | { axis: { kind: "index"; title: string }; points: LineChartIndexPoint[] }
  | { axis: { kind: "labels"; title: string }; points: LineChartLabelPoint[] }
);

/** Até 10 de distância, uma marca por inteiro; acima, as do d3, já inteiras. */
const DENSE_TICKS = 10;

/** O gráfico carregando, na altura dele (também para o esqueleto da página). */
export function LineChartSkeleton() {
  return <div aria-hidden className={styles.skeleton} />;
}

const Canvas = dynamic(() => import("./line-chart-canvas"), {
  ssr: false,
  loading: LineChartSkeleton,
});

/**
 * As opções do eixo X (`bottom`): o tempo pela `date`, a contagem e os nomes
 * pela `key`. A contagem não começa no zero (a rodada 1 é a primeira) e só
 * marca inteiros; os nomes seguem a ordem em que aparecem na lista.
 */
function bottomAxis(
  axis: LineChartAxis,
  points: LineChartPoint[],
  dateTitle: string,
  locale: string,
): NonNullable<LineChartOptions["axes"]>["bottom"] {
  if (axis.kind === "time") {
    return {
      mapsTo: "date",
      scaleType: "time" as ScaleTypes,
      title: dateTitle,
    };
  }
  const keys = points.map((p) => ("key" in p ? p.key : ""));
  if (axis.kind === "labels") {
    return {
      mapsTo: "key",
      scaleType: "labels" as ScaleTypes,
      title: axis.title,
      domain: [...new Set(keys)],
    };
  }
  const numbers = keys.filter((k): k is number => typeof k === "number");
  const min = Math.min(...numbers);
  const max = Math.max(...numbers);
  const dense = numbers.length > 0 && max - min <= DENSE_TICKS;
  return {
    mapsTo: "key",
    scaleType: "linear" as ScaleTypes,
    title: axis.title,
    includeZero: false,
    ticks: {
      ...(dense && {
        values: Array.from({ length: max - min + 1 }, (_, i) => min + i),
      }),
      formatter: (tick: number | Date) =>
        typeof tick === "number" && Number.isInteger(tick)
          ? tick.toLocaleString(locale)
          : "",
    },
  };
}

/**
 * Gráfico de linha (`LineChart` do Carbon Charts), para como um número mudou
 * ao longo de algo: o tempo (a evolução do rating, o padrão), uma contagem
 * (`axis={{ kind: "index", title }}`, pontos com `key` inteiro: a rodada) ou
 * nomes em ordem (`kind: "labels"`, `key` de texto: as fases). Vai dentro de
 * um `Panel`: o tema do gráfico segue o do site (`white` no claro, `g90`, a
 * camada do `Panel`, no escuro) e muda junto com ele. O pacote do gráfico e o
 * CSS dele só carregam no navegador e só na página que o usa; enquanto
 * chegam, o esqueleto na altura do gráfico. Sem legenda com uma série só (o
 * título da seção diz o que é; com mais de uma, a legenda aparece), sem a
 * barra de ferramentas (a alternativa em tabela é a lista que a página já
 * tem) e com o tooltip do Carbon, com a data e o valor no idioma da página. O
 * eixo do valor não começa no zero: a variação é pequena perto do valor.
 *
 * ```tsx
 * <LineChart points={[{ group: "Rating", date, value: 1540 }]} label="Rating ao longo do tempo" valueTitle="Rating" />
 * <LineChart axis={{ kind: "index", title: "Rodada" }} points={[{ group: "Pontos", key: 1, value: 3 }]} label="Pontos por rodada" valueTitle="Pontos" />
 * ```
 */
export function LineChart({
  points,
  label,
  valueTitle,
  axis = { kind: "time" },
}: Props) {
  const { base, locale } = useChartBase(label);
  const t = useTranslations("Common.chart");
  const groups = new Set(points.map((p) => p.group));
  const options: LineChartOptions = {
    ...base,
    height: "100%",
    legend: { enabled: groups.size > 1 },
    axes: {
      bottom: bottomAxis(axis, points, t("date"), locale),
      left: {
        mapsTo: "value",
        scaleType: "linear" as ScaleTypes,
        title: valueTitle,
        includeZero: false,
      },
    },
    points: { radius: 3 },
    curve: "curveLinear",
  };
  return (
    <div className={styles.chart}>
      <Canvas points={points} options={options} />
    </div>
  );
}
