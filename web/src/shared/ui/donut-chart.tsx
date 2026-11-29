"use client";

import type { DonutChartOptions } from "@carbon/charts-react";
import dynamic from "next/dynamic";
import { useTranslations } from "next-intl";
import { useCallback, useMemo } from "react";

import { useChartBase } from "@/shared/hooks/use-chart-base";
import {
  type ChartTones,
  swatchHtml,
  toneScale,
  tooltipHtml,
} from "./chart-colors";
import { type ChartTable, useChartToolbar } from "./chart-table";
import styles from "./donut-chart.module.scss";

/** Uma fatia: o nome (a cor e a legenda) e a contagem. */
export type DonutChartSlice = { group: string; value: number };

type Props = {
  /** As fatias, poucas (até 6: os 5 mais e "Outros"). O Carbon as ordena da maior para a menor. */
  slices: DonutChartSlice[];
  /** O que o gráfico mostra: leitor de tela, título da tabela e nome do CSV ("Placares das séries"). */
  label: string;
  /** O que o número do meio conta, embaixo dele ("Séries"); também o cabeçalho da contagem na tabela. */
  centerLabel: string;
  /** O que as fatias são, no cabeçalho da tabela ("Placar"); sem ele, "Nome". */
  categoryTitle?: string;
  /** A cor com significado de cada fatia ("Outros" em `neutral`); sem ela, a paleta. */
  tones?: ChartTones;
};

/**
 * A ordem das fatias em volta da rosca e na tabela: da maior para a menor,
 * com as de `tone` `neutral` ("Outros") por último, que não são uma
 * categoria a comparar. A legenda segue a ordem do Carbon, só pelo tamanho.
 */
function bySize(tones: ChartTones | undefined) {
  const last = (slice: DonutChartSlice) => tones?.[slice.group] === "neutral";
  return (a: DonutChartSlice, b: DonutChartSlice) =>
    Number(last(a)) - Number(last(b)) || b.value - a.value;
}

/** O gráfico carregando, dentro do bloco dele. */
function DonutChartLoading() {
  return <div aria-hidden className={styles.skeleton} />;
}

/** O gráfico carregando, na altura dele, para o esqueleto da página. */
export function DonutChartSkeleton() {
  return (
    <div data-chart-toolbar="" className={styles.chart}>
      <DonutChartLoading />
    </div>
  );
}

const Canvas = dynamic(() => import("./chart-canvas"), {
  ssr: false,
  loading: DonutChartLoading,
});

/**
 * Rosca (`DonutChart` do Carbon Charts) para a parte do todo com poucas
 * fatias: os placares das séries (2–0, 2–1), os campeões de um jogador (os 5
 * mais e "Outros"). Nunca para ranking de muitos itens: barras ordenadas
 * (`BarChart`) comparam melhor. No meio, o total e o que ele conta; em volta,
 * a porcentagem de cada fatia, a legenda embaixo e, no tooltip e na tabela,
 * a contagem com a porcentagem ("5 (42%)"). A barra de ferramentas, o tema
 * e o carregamento como os do `BarChart`; a altura é fixa (320px).
 *
 * ```tsx
 * <DonutChart
 *   label="Placares das séries"
 *   centerLabel="Séries"
 *   categoryTitle="Placar"
 *   slices={[{ group: "2–0", value: 7 }, { group: "2–1", value: 5 }]}
 * />
 * ```
 */
export function DonutChart({
  slices,
  label,
  centerLabel,
  categoryTitle,
  tones,
}: Props) {
  const t = useTranslations("Common.chart");
  const { base, locale, percent } = useChartBase(label);
  const total = slices.reduce((sum, slice) => sum + slice.value, 0);
  const groups = useMemo(
    () =>
      [...slices].sort((a, b) => b.value - a.value).map((slice) => slice.group),
    [slices],
  );
  const share = useCallback(
    (value: number) =>
      t("share", {
        count: value.toLocaleString(locale),
        percent: percent(total ? (value / total) * 100 : 0),
      }),
    [t, locale, percent, total],
  );

  const table = useMemo<ChartTable>(
    () => ({
      headers: [categoryTitle ?? t("name"), centerLabel],
      rows: [...slices]
        .sort(bySize(tones))
        .map((slice) => [slice.group, share(slice.value)]),
    }),
    [slices, categoryTitle, centerLabel, share, tones, t],
  );
  const toolbar = useChartToolbar(label, table);

  const options = useMemo<DonutChartOptions>(
    () => ({
      ...base,
      ...toolbar.options,
      height: "100%",
      resizable: true,
      color: { scale: toneScale(tones) },
      legend: { alignment: "center" },
      pie: {
        alignment: "center",
        sortFunction: bySize(tones),
        labels: {
          formatter: (slice: { value: number }) =>
            percent(total ? (slice.value / total) * 100 : 0),
        },
      },
      donut: {
        alignment: "center",
        center: {
          label: centerLabel,
          numberFormatter: (value: number) =>
            Math.round(value).toLocaleString(locale),
        },
      },
      tooltip: {
        customHTML: (hovered: { label?: string; value?: number }[]) => {
          const slice = hovered[0] ?? {};
          const group = String(slice.label ?? "");
          return tooltipHtml([
            {
              label: group,
              value: share(Number(slice.value ?? 0)),
              swatch: swatchHtml(group, groups, tones),
            },
          ]);
        },
      },
    }),
    [
      base,
      toolbar.options,
      tones,
      percent,
      total,
      centerLabel,
      locale,
      share,
      groups,
    ],
  );
  return (
    <>
      <div data-chart-toolbar="" className={styles.chart}>
        <Canvas kind="donut" data={slices} options={options} />
      </div>
      {toolbar.modal}
    </>
  );
}
