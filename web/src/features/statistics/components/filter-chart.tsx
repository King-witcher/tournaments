"use client";

import type { ComponentProps } from "react";

import { BarChart } from "@/shared/ui/bar-chart";
import { StackedBarChart } from "@/shared/ui/stacked-bar-chart";
import { useStatisticsQuery } from "../hooks/use-statistics-query";

type Filter = {
  /** O filtro que o clique numa barra aplica. */
  param: "map" | "champion";
  /** O slug de cada categoria (o nome na barra). */
  slugs: Record<string, string>;
};

type Props =
  | ({ chart: "bar" } & Omit<ComponentProps<typeof BarChart>, "onSelect"> &
      Filter)
  | ({ chart: "stacked" } & Omit<
      ComponentProps<typeof StackedBarChart>,
      "onSelect"
    > &
      Filter);

/**
 * O gráfico de mapas ou de campeões em que clicar numa barra filtra a página
 * por ela (o atalho do campo Mapa ou Campeão), mantendo os outros filtros.
 */
export function FilterChart(props: Props) {
  const { apply } = useStatisticsQuery();
  const { param, slugs } = props;
  const onSelect = (name: string) => {
    const slug = slugs[name];
    if (slug) apply({ [param]: slug });
  };
  if (props.chart === "stacked") {
    const { chart: _, param: __, slugs: ___, ...rest } = props;
    return <StackedBarChart {...rest} onSelect={onSelect} />;
  }
  const { chart: _, param: __, slugs: ___, ...rest } = props;
  return <BarChart {...rest} onSelect={onSelect} />;
}
