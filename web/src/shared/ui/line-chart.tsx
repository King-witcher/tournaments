"use client";

import type { LineChartOptions, ScaleTypes } from "@carbon/charts-react";
import dynamic from "next/dynamic";
import { useTranslations } from "next-intl";
import { type ReactNode, useMemo } from "react";

import { useChartBase } from "@/shared/hooks/use-chart-base";
import { cn } from "@/shared/lib/cn";
import { type ChartTable, useChartToolbar } from "./chart-table";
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
  /**
   * A barra de ferramentas ("Mostrar como tabela", exportar): onde o gráfico
   * não tem a tabela ao lado. Sem ela, a página dá os números de outro jeito
   * (a evolução do rating tem a aba Partidas).
   */
  toolbar?: boolean;
} & (
  | { axis?: { kind: "time" }; points: LineChartTimePoint[] }
  | { axis: { kind: "index"; title: string }; points: LineChartIndexPoint[] }
  | { axis: { kind: "labels"; title: string }; points: LineChartLabelPoint[] }
);

/** Até 10 de distância, uma marca por inteiro; acima, as do d3, já inteiras. */
const DENSE_TICKS = 10;

/** O gráfico carregando, dentro do bloco dele. */
function LineChartLoading() {
  return <div aria-hidden className={styles.skeleton} />;
}

/** O gráfico carregando, na altura dele, para o esqueleto da página (com `toolbar`, o do gráfico com ela). */
export function LineChartSkeleton({ toolbar = false }: { toolbar?: boolean }) {
  return (
    <ChartBlock toolbar={toolbar}>
      <LineChartLoading />
    </ChartBlock>
  );
}

/** O bloco do gráfico; com a barra, o `ChartPanel` o sobe até o título. */
function ChartBlock({
  toolbar,
  children,
}: {
  toolbar: boolean;
  children: ReactNode;
}) {
  return (
    <div
      data-chart-toolbar={toolbar ? "" : undefined}
      className={cn(styles.chart, toolbar && styles.withToolbar)}
    >
      {children}
    </div>
  );
}

const Canvas = dynamic(() => import("./line-chart-canvas"), {
  ssr: false,
  loading: LineChartLoading,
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
 * título da seção diz o que é; com mais de uma, a legenda aparece), com a
 * barra de ferramentas só com `toolbar` ("Mostrar como tabela", exportar)
 * e com o tooltip do Carbon, com a data e o valor no idioma da página. O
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
  toolbar: withToolbar = false,
}: Props) {
  const { base, locale } = useChartBase(label);
  const t = useTranslations("Common.chart");
  const groups = useMemo(
    () => [...new Set(points.map((p) => p.group))],
    [points],
  );
  // A tabela: uma linha por ponto do eixo X (a data, a rodada, o nome) e uma
  // coluna por série.
  const timeAxis = axis.kind === "time";
  const keyHeader = axis.kind === "time" ? t("date") : axis.title;
  const table = useMemo<ChartTable>(() => {
    const keyOf = (p: LineChartPoint) => ("date" in p ? p.date : String(p.key));
    const keys = [...new Set(points.map(keyOf))];
    const keyLabel = (key: string) =>
      timeAxis
        ? new Date(key).toLocaleDateString(locale, {
            day: "numeric",
            month: "short",
            year: "numeric",
          })
        : key;
    return {
      headers: [keyHeader, ...groups],
      rows: keys.map((key) => [
        keyLabel(key),
        ...groups.map(
          (group) =>
            points
              .find((p) => p.group === group && keyOf(p) === key)
              ?.value.toLocaleString(locale) ?? "",
        ),
      ]),
    };
  }, [points, groups, timeAxis, keyHeader, locale]);
  const toolbar = useChartToolbar(label, table);
  const axisKind = axis.kind;
  const axisTitle = axis.kind === "time" ? "" : axis.title;
  const dateTitle = t("date");
  const options = useMemo<LineChartOptions>(
    () => ({
      ...base,
      ...(withToolbar && toolbar.options),
      height: "100%",
      legend: { enabled: groups.length > 1 },
      axes: {
        bottom: bottomAxis(
          axisKind === "time"
            ? { kind: "time" }
            : { kind: axisKind, title: axisTitle },
          points,
          dateTitle,
          locale,
        ),
        left: {
          mapsTo: "value",
          scaleType: "linear" as ScaleTypes,
          title: valueTitle,
          includeZero: false,
        },
      },
      points: { radius: 3 },
      curve: "curveLinear",
    }),
    [
      base,
      withToolbar,
      toolbar.options,
      groups.length,
      axisKind,
      axisTitle,
      points,
      dateTitle,
      locale,
      valueTitle,
    ],
  );
  return (
    <>
      <ChartBlock toolbar={withToolbar}>
        <Canvas points={points} options={options} />
      </ChartBlock>
      {toolbar.modal}
    </>
  );
}
