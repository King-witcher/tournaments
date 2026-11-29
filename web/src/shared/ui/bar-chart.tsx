"use client";

import type { BarChartOptions, ScaleTypes } from "@carbon/charts-react";
import dynamic from "next/dynamic";
import { useTranslations } from "next-intl";
import { useMemo } from "react";

import { useChartBase } from "@/shared/hooks/use-chart-base";
import {
  BarChartLayout,
  BarChartLoading,
  type BarChartShape,
} from "./bar-chart-layout";
import { swatchHtml, tooltipHtml } from "./chart-colors";
import { type ChartTable, useChartToolbar } from "./chart-table";

/**
 * Uma barra: a série (`group`, a cor), a categoria (`key`, o rótulo) e o
 * valor. Em `percent`, `value` é a contagem e `total` a amostra (3 de 5).
 */
export type BarChartBar = {
  group: string;
  key: string;
  value: number;
  total?: number;
};

type Props = {
  /**
   * As barras. As categorias saem na ordem em que aparecem na lista, de cima
   * para baixo (mande já ordenada: o ranking); as séries, na ordem em que
   * aparecem, levam as cores da paleta.
   */
  bars: BarChartBar[];
  /** O que o gráfico mostra: leitor de tela, título da tabela e nome do CSV ("Mapas mais banidos"). */
  label: string;
  /** O título do eixo do valor ("Séries", "Taxa de ban"). */
  valueTitle: string;
  /** O que as categorias são, no cabeçalho da tabela e no tooltip ("Mapa"); sem ele, "Nome". */
  categoryTitle?: string;
  /**
   * Em porcentagem: cada barra é `value` de `total` (a taxa), o eixo vai de 0
   * a 100% e o tooltip e a tabela mostram a amostra ("60% · 3 de 5").
   */
  percent?: boolean;
  /**
   * Clicar numa barra chama com a categoria (`key`): o atalho para filtrar a
   * página por ela, com o cursor de clique nas barras. O caminho principal e
   * acessível do filtro continua o campo da página (o clique não tem teclado).
   */
  onSelect?: (key: string) => void;
};

/** Até 10, uma marca por inteiro; acima, as do d3, já inteiras. */
const DENSE_TICKS = 10;

/** As marcas do eixo em porcentagem. */
const PERCENT_TICKS = [0, 25, 50, 75, 100];

const Canvas = dynamic(() => import("./chart-canvas"), {
  ssr: false,
  loading: BarChartLoading,
});

/**
 * O gráfico carregando, para o esqueleto da página: com `categories` (o
 * número esperado), `legend` (duas séries ou mais) e `grouped` (agrupadas),
 * a mesma altura do gráfico; sem eles, a mínima.
 */
export function BarChartSkeleton({
  categories = 0,
  grouped = false,
  legend = grouped,
}: BarChartShape & { categories?: number }) {
  return (
    <BarChartLayout categories={categories} legend={legend} grouped={grouped}>
      <BarChartLoading />
    </BarChartLayout>
  );
}

/** A porcentagem de `value` em `total` (0 a 100), sem amostra 0. */
function share(value: number, total: number | undefined) {
  return total ? (value / total) * 100 : 0;
}

/**
 * Gráfico de barras horizontais (`SimpleBarChart` do Carbon Charts; com duas
 * séries ou mais, `GroupedBarChart`), para um ranking de categorias de rótulo
 * longo: um gráfico por pergunta (mais banidos, mais escolhidos, taxa de
 * vitória), ordenado pelo próprio número. As categorias ficam no eixo da
 * esquerda, na ordem da lista (a primeira em cima), e o valor embaixo, a
 * partir do zero; com valores inteiros, só marcas inteiras; em `percent`, de
 * 0 a 100%. A altura cresce com o número de categorias (uma faixa por
 * categoria, com um mínimo), para 20 mapas caberem legíveis; no celular,
 * cabe na largura (o rótulo longo é cortado, com o nome inteiro no tooltip).
 * Legenda com duas séries ou mais (clicar nela esconde uma), sem animação; as
 * cores são as da paleta do pacote, em ordem. No canto de cima, a barra de
 * ferramentas: "Mostrar como tabela", a alternativa acessível, e exportar
 * (CSV e PNG). Vai num `ChartPanel` (o título, o subtítulo e a frase sem
 * dado), com o mesmo tema, o carregamento só no navegador e só na página que
 * o usa, e o esqueleto na altura do gráfico.
 *
 * ```tsx
 * <BarChart
 *   label="Mapas mais banidos"
 *   categoryTitle="Mapa"
 *   valueTitle="Taxa de ban"
 *   percent
 *   onSelect={(map) => setFilter({ map })}
 *   bars={[
 *     { group: "Taxa de ban", key: "Blood Covenant", value: 3, total: 5 },
 *     { group: "Taxa de ban", key: "Awoken", value: 1, total: 4 },
 *   ]}
 * />
 * ```
 */
export function BarChart({
  bars,
  label,
  valueTitle,
  categoryTitle,
  percent = false,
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
  const grouped = groups.length > 1;
  const keyTitle = categoryTitle ?? t("name");

  const data = useMemo(
    () =>
      percent
        ? bars.map((bar) => ({
            group: bar.group,
            key: bar.key,
            value: share(bar.value, bar.total),
            count: bar.value,
            total: bar.total ?? 0,
          }))
        : bars,
    [bars, percent],
  );

  const table = useMemo<ChartTable>(() => {
    const cell = (bar: BarChartBar | undefined) =>
      bar === undefined
        ? ""
        : percent
          ? rate(bar.value, bar.total ?? 0)
          : bar.value.toLocaleString(locale);
    if (!grouped && percent) {
      return {
        headers: [keyTitle, valueTitle, t("sample")],
        rows: bars.map((bar) => [
          bar.key,
          formatPercent(share(bar.value, bar.total)),
          t("count", { count: bar.value, total: bar.total ?? 0 }),
        ]),
      };
    }
    return {
      headers: [keyTitle, ...(grouped ? groups : [valueTitle])],
      rows: categories.map((key) => [
        key,
        ...groups.map((group) =>
          cell(bars.find((bar) => bar.key === key && bar.group === group)),
        ),
      ]),
    };
  }, [
    bars,
    categories,
    groups,
    grouped,
    percent,
    keyTitle,
    valueTitle,
    locale,
    rate,
    formatPercent,
    t,
  ]);
  const toolbar = useChartToolbar(label, table);

  // As mesmas opções enquanto os dados não mudam: opções novas redesenham o
  // gráfico e recriam os botões da barra (o foco não voltaria ao da tabela).
  const options = useMemo<BarChartOptions>(() => {
    const max = Math.max(0, ...bars.map((bar) => bar.value));
    const integers = bars.every((bar) => Number.isInteger(bar.value));
    return {
      ...base,
      ...toolbar.options,
      height: "100%",
      legend: { enabled: grouped },
      tooltip: {
        customHTML: (hovered: Record<string, unknown>[]) => {
          const bar = hovered[0] ?? {};
          const group = String(bar.group ?? "");
          const value = Number(bar[percent ? "count" : "value"] ?? 0);
          return tooltipHtml([
            { label: String(bar.key ?? ""), bold: true },
            {
              label: grouped ? group : valueTitle,
              value: percent
                ? rate(value, Number(bar.total ?? 0))
                : value.toLocaleString(locale),
              swatch: grouped
                ? swatchHtml(group, groups, undefined)
                : undefined,
            },
          ]);
        },
      },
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
          ...(percent
            ? {
                domain: [0, 100],
                ticks: {
                  values: PERCENT_TICKS,
                  formatter: (tick: number | Date) =>
                    typeof tick === "number" ? formatPercent(tick) : "",
                },
              }
            : integers && {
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
    bars,
    base,
    toolbar.options,
    grouped,
    groups,
    categories,
    percent,
    valueTitle,
    rate,
    locale,
    formatPercent,
  ]);
  return (
    <>
      <BarChartLayout
        categories={categories.length}
        legend={grouped}
        grouped={grouped}
        selectable={onSelect !== undefined}
      >
        <Canvas
          kind={grouped ? "grouped-bar" : "simple-bar"}
          data={data}
          options={options}
          onBarClick={
            onSelect ? (datum) => onSelect(String(datum.key)) : undefined
          }
        />
      </BarChartLayout>
      {toolbar.modal}
    </>
  );
}
