import type { Meta, StoryObj } from "@storybook/nextjs-vite";

import type { BarChartBar } from "./bar-chart";
import { BarChartSkeleton } from "./bar-chart";
import { ChartPanel } from "./chart-panel";
import { StackedBarChart } from "./stacked-bar-chart";

const CHAMPIONS = [
  "Ranger",
  "Anarki",
  "Galena",
  "Nyx",
  "Scalebearer",
  "Sorlag",
  "Strogg & Peeker",
];

/** Vitórias e derrotas de cada campeão, do mais jogado ao menos. */
const outcomes: BarChartBar[] = CHAMPIONS.flatMap((key, i) => [
  { group: "Vitórias", key, value: 6 - i + (i % 2) },
  { group: "Derrotas", key, value: 1 + ((i * 3) % 4) },
]);

const MAP_VETO = [
  ["Blood Covenant", 1, 4, 2, 0],
  ["Ruins of Sarnath", 2, 3, 1, 1],
  ["Awoken", 4, 1, 1, 1],
  ["Corrupted Keep", 5, 1, 0, 1],
  ["Molten Falls", 6, 0, 1, 0],
] as const;

/** O que cada mapa foi nas séries com ele no pool. */
const veto: BarChartBar[] = MAP_VETO.flatMap(
  ([key, banned, picked, decider, left]) => [
    { group: "Banido", key, value: banned },
    { group: "Escolhido", key, value: picked },
    { group: "Decisivo", key, value: decider },
    { group: "Sobrou", key, value: left },
  ],
);

const meta = {
  title: "Estado e conteúdo/StackedBarChart",
  component: StackedBarChart,
  args: {
    bars: outcomes,
    label: "Vitórias e derrotas por campeão",
    categoryTitle: "Campeão",
    valueTitle: "Partidas",
    tones: { Vitórias: "positive", Derrotas: "negative" },
  },
  decorators: [
    (Story) => (
      <ChartPanel title="Vitórias e derrotas">
        <Story />
      </ChartPanel>
    ),
  ],
} satisfies Meta<typeof StackedBarChart>;

export default meta;
type Story = StoryObj<typeof meta>;

/** Em contagem: o tamanho da barra é o total de partidas. */
export const Default: Story = {};

/** Em 100%: a proporção de cada mapa, com as cores que leem sem legenda. */
export const Percent: Story = {
  args: {
    bars: veto,
    label: "O que cada mapa foi no veto",
    categoryTitle: "Mapa",
    valueTitle: "Das séries com o mapa no pool",
    percent: true,
    tones: {
      Banido: "negative",
      Escolhido: "positive",
      Decisivo: "positive-secondary",
      Sobrou: "neutral",
    },
  },
};

/** Sem `tones`: a paleta do pacote, em ordem. */
export const Palette: Story = {
  args: { tones: undefined },
};

export const Phone: Story = {
  args: Percent.args,
  globals: { viewport: { value: "phone" } },
};

/** O esqueleto, com o lugar da legenda. */
export const Skeleton: Story = {
  render: () => <BarChartSkeleton categories={7} legend />,
};
