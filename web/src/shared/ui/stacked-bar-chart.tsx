"use client";

import type { ScaleTypes, StackedBarChartOptions } from "@carbon/charts-react";
import dynamic from "next/dynamic";
import { useTranslations } from "next-intl";
import { useMemo } from "react";

import { useChartBase } from "@/shared/hooks/use-chart-base";
import type { BarChartBar } from "./bar-chart";
import { BarChartLayout, BarChartLoading } from "./bar-chart-layout";
import {
  type ChartTones,
  swatchHtml,
  toneScale,
  tooltipHtml,
} from "./chart-colors";
import { type ChartTable, useChartToolbar } from "./chart-table";

type Props = {
  /**
   * As partes de cada categoria, em contagem (`total` não se usa). As
   * categorias saem na ordem da lista, de cima para baixo; as séries, na
   * ordem em que aparecem, da esquerda para a direita e na legenda.
   */
  bars: BarChartBar[];
  /** O que o gráfico mostra: leitor de tela, título da tabela e nome do CSV. */
  label: string;
  /** O título do eixo do valor ("Partidas", "Das séries com o mapa no pool"). */
  valueTitle: string;
  /** O que as categorias são ("Mapa"), no cabeçalho da tabela; sem ele, "Nome". */
  categoryTitle?: string;
  /**
   * 100%: cada categoria vira a parte de cada série no total dela (o eixo de
   * 0 a 100%, a amostra no tooltip, "60% · 3 de 5"), para comparar a
   * proporção entre categorias de amostras diferentes.
   */
  percent?: boolean;
  /** A cor com significado de cada série (vitória teal, derrota roxo); sem ela, a paleta. */
  tones?: ChartTones;
  /** Clicar numa barra chama com a categoria (`key`), como no `BarChart`. */
  onSelect?: (key: string) => void;
};

/** Até 10, uma marca por inteiro; acima, as do d3, já inteiras. */
const DENSE_TICKS = 10;

const PERCENT_TICKS = [0, 25, 50, 75, 100];

const Canvas = dynamic(() => import("./chart-canvas"), {
  ssr: false,
  loading: BarChartLoading,
});

/**
 * Barras horizontais empilhadas (`StackedBarChart` do Carbon Charts): a parte
 * de cada série no todo de cada categoria. Em contagem, o tamanho da barra é
 * o total (vitórias e derrotas de cada campeão); em `percent`, toda barra vai
 * a 100% e compara a proporção (banido, escolhido, decisivo e sobrou de cada
 * mapa). Com `tones`, as séries levam as cores que leem sem legenda
 * (`positive` teal, `negative` roxo, `neutral` cinza); a legenda fica
 * embaixo, sem esconder série no clique em `percent` (a barra deixaria de
 * somar 100%). O mais, como o `BarChart`: altura pelas categorias, a
 * barra de ferramentas com a tabela (cada parte com a porcentagem e o total
 * da categoria) e a exportação, o clique como filtro e o esqueleto
 * (`BarChartSkeleton` com `legend`).
 *
 * ```tsx
 * <StackedBarChart
 *   label="Vitórias e derrotas por campeão"
 *   categoryTitle="Campeão"
 *   valueTitle="Partidas"
 *   tones={{ Vitórias: "positive", Derrotas: "negative" }}
 *   bars={[
 *     { group: "Vitórias", key: "Ranger", value: 4 },
 *     { group: "Derrotas", key: "Ranger", value: 1 },
 *   ]}
 * />
 * ```
 */
export function StackedBarChart({
  bars,
  label,
  valueTitle,
  categoryTitle,
  percent = false,
  tones,
  onSelect,
}: Props) {
  const t = useTranslations("Common.chart");
  const { base, locale, rate, percent: formatPercent } = useChartBase(label);
  const categories = useMemo(
    () => [...new Set(bars.map((bar) => bar.key))],
    [bars],
  );
  const groups = useMemo(
    () => [...new Set(bars.map((bar) => bar.group))],
    [bars],
  );
  const totals = useMemo(() => {
    const sums = new Map<string, number>();
    for (const bar of bars) {
      sums.set(bar.key, (sums.get(bar.key) ?? 0) + bar.value);
    }
    return sums;
  }, [bars]);

  const data = useMemo(
    () =>
      bars.map((bar) => {
        const total = totals.get(bar.key) ?? 0;
        return {
          group: bar.group,
          key: bar.key,
          value: percent ? (total ? (bar.value / total) * 100 : 0) : bar.value,
          count: bar.value,
          total,
        };
      }),
    [bars, totals, percent],
  );

  const table = useMemo<ChartTable>(
    () => ({
      headers: [categoryTitle ?? t("name"), ...groups, t("total")],
      rows: categories.map((key) => {
        const total = totals.get(key) ?? 0;
        return [
          key,
          ...groups.map((group) => {
            const count =
              bars.find((bar) => bar.key === key && bar.group === group)
                ?.value ?? 0;
            return percent
              ? t("share", {
                  count: count.toLocaleString(locale),
                  percent: formatPercent(total ? (count / total) * 100 : 0),
                })
              : count.toLocaleString(locale);
          }),
          total.toLocaleString(locale),
        ];
      }),
    }),
    [
      bars,
      categories,
      groups,
      totals,
      percent,
      categoryTitle,
      locale,
      formatPercent,
      t,
    ],
  );
  const toolbar = useChartToolbar(label, table);

  // As mesmas opções enquanto os dados não mudam (o foco volta ao botão da
  // tabela, que um redesenho recriaria).
  const options = useMemo<StackedBarChartOptions>(() => {
    const max = Math.max(0, ...totals.values());
    return {
      ...base,
      ...toolbar.options,
      height: "100%",
      legend: { enabled: true, clickable: !percent },
      color: { scale: toneScale(tones) },
      tooltip: {
        customHTML: (hovered: Record<string, unknown>[]) => {
          const bar = hovered[0] ?? {};
          const group = String(bar.group ?? "");
          const count = Number(bar.count ?? 0);
          return tooltipHtml([
            { label: String(bar.key ?? ""), bold: true },
            {
              label: group,
              value: percent
                ? rate(count, Number(bar.total ?? 0))
                : count.toLocaleString(locale),
              swatch: swatchHtml(group, groups, tones),
            },
          ]);
        },
      },
      axes: {
        left: {
          mapsTo: "key",
          scaleType: "labels" as ScaleTypes,
          // A escala de nomes vai de baixo para cima: invertida, a primeira
          // categoria fica em cima.
          domain: [...categories].reverse(),
        },
        bottom: {
          mapsTo: "value",
          scaleType: "linear" as ScaleTypes,
          stacked: true,
          title: valueTitle,
          includeZero: true,
          ...(percent
            ? {
                domain: [0, 100],
                ticks: {
                  values: PERCENT_TICKS,
                  formatter: (tick: number | Date) =>
                    typeof tick === "number" ? formatPercent(tick) : "",
                },
              }
            : {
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
  }, [
    base,
    toolbar.options,
    totals,
    percent,
    tones,
    groups,
    categories,
    valueTitle,
    rate,
    locale,
    formatPercent,
  ]);
  return (
    <>
      <BarChartLayout
        categories={categories.length}
        legend
        selectable={onSelect !== undefined}
      >
        <Canvas
          kind="stacked-bar"
          data={data}
          options={options}
          onBarClick={
            onSelect
              ? (datum) => {
                  const stack = datum.data as { sharedStackKey?: string };
                  if (stack?.sharedStackKey) onSelect(stack.sharedStackKey);
                }
              : undefined
          }
        />
      </BarChartLayout>
      {toolbar.modal}
    </>
  );
}
