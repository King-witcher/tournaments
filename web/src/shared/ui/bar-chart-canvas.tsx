"use client";

import "@carbon/charts-react/styles.css";

import type { BarChartOptions } from "@carbon/charts-react";
import { GroupedBarChart, SimpleBarChart } from "@carbon/charts-react";

import type { BarChartBar } from "./bar-chart";

type Props = {
  bars: BarChartBar[];
  options: BarChartOptions;
  /** Duas séries ou mais: as barras lado a lado em cada categoria. */
  grouped: boolean;
};

/**
 * O `GroupedBarChart` (ou o `SimpleBarChart`, com uma série) do Carbon Charts
 * com o CSS dele: só o `BarChart` o importa, por `next/dynamic`, para o
 * pacote e o CSS só chegarem à página que tem gráfico.
 */
export default function BarChartCanvas({ bars, options, grouped }: Props) {
  return grouped ? (
    <GroupedBarChart data={bars} options={options} />
  ) : (
    <SimpleBarChart data={bars} options={options} />
  );
}
