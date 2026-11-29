"use client";

import "@carbon/charts-react/styles.css";

import type {
  BarChartOptions,
  ChartTabularData,
  DonutChartOptions,
  GaugeChartOptions,
  StackedBarChartOptions,
} from "@carbon/charts-react";
import {
  DonutChart,
  GaugeChart,
  GroupedBarChart,
  SimpleBarChart,
  StackedBarChart,
} from "@carbon/charts-react";
import { useEffect, useRef } from "react";

/** O tipo do gráfico e as opções dele. */
export type ChartCanvasSpec =
  | { kind: "simple-bar" | "grouped-bar"; options: BarChartOptions }
  | { kind: "stacked-bar"; options: StackedBarChartOptions }
  | { kind: "donut"; options: DonutChartOptions }
  | { kind: "gauge"; options: GaugeChartOptions };

type Props = ChartCanvasSpec & {
  data: ChartTabularData;
  /** Clique numa barra, com o dado dela (o `datum` do Carbon Charts). */
  onBarClick?: (datum: Record<string, unknown>) => void;
};

/** O que o gráfico montado expõe: o barramento de eventos do pacote. */
type Mounted = {
  chart?: {
    services: {
      events: {
        addEventListener: (type: string, listener: EventListener) => void;
        removeEventListener: (type: string, listener: EventListener) => void;
      };
    };
  };
};

/**
 * Os gráficos do Carbon Charts que a `shared/ui` usa, com o CSS do pacote:
 * só os invólucros (`BarChart`, `StackedBarChart`, `DonutChart`, `RateRing`)
 * o importam, por `next/dynamic`, para o pacote e o CSS só chegarem à página
 * que tem gráfico (o `LineChart` tem o dele, com o idioma do eixo do tempo).
 * O clique numa barra vem do barramento de eventos do pacote (`bar-click`).
 */
export default function ChartCanvas(props: Props) {
  const ref = useRef<Mounted>(null);
  const { onBarClick } = props;
  const click = useRef(onBarClick);
  useEffect(() => {
    click.current = onBarClick;
  });
  const listening = onBarClick !== undefined;
  useEffect(() => {
    const events = ref.current?.chart?.services.events;
    if (!events || !listening) return;
    const listener: EventListener = (event) => {
      const detail = (event as CustomEvent<{ datum?: Record<string, unknown> }>)
        .detail;
      if (detail?.datum) click.current?.(detail.datum);
    };
    events.addEventListener("bar-click", listener);
    return () => events.removeEventListener("bar-click", listener);
  }, [listening]);

  // O `ref` do componente de classe dá o gráfico montado (`chart`).
  const mounted = ref as never;
  switch (props.kind) {
    case "simple-bar":
      return (
        <SimpleBarChart
          ref={mounted}
          data={props.data}
          options={props.options}
        />
      );
    case "grouped-bar":
      return (
        <GroupedBarChart
          ref={mounted}
          data={props.data}
          options={props.options}
        />
      );
    case "stacked-bar":
      return (
        <StackedBarChart
          ref={mounted}
          data={props.data}
          options={props.options}
        />
      );
    case "donut":
      return (
        <DonutChart ref={mounted} data={props.data} options={props.options} />
      );
    case "gauge":
      return (
        <GaugeChart ref={mounted} data={props.data} options={props.options} />
      );
  }
}
