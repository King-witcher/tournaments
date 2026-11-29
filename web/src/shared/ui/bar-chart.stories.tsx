import type { Meta, StoryObj } from "@storybook/nextjs-vite";
import { useState } from "react";

import { BarChart, type BarChartBar, BarChartSkeleton } from "./bar-chart";
import { ChartPanel } from "./chart-panel";

const MAPS = [
  "Blood Covenant",
  "Ruins of Sarnath",
  "Awoken",
  "Corrupted Keep",
  "Vale of Pnath",
  "Molten Falls",
  "Church of Azathoth",
  "Deep Embrace",
  "Tempest Shrine",
  "Insomnia",
  "Exile",
  "Lockbox",
  "Burial Chamber",
  "Tower of Koth",
  "Citadel",
  "The Longest Yard",
  "Blood Run",
  "Cursed Sanctum",
  "Lost Fortress",
  "Ruins of Sarnath (Remastered)",
];

/** Os mapas mais jogados primeiro, cada um com as vezes em que foi banido. */
function maps(count: number): BarChartBar[] {
  return MAPS.slice(0, count).flatMap((key, i) => [
    { group: "Jogado", key, value: count * 2 - i * 2 },
    { group: "Banido", key, value: (i * 7) % 9 },
  ]);
}

/** A taxa de ban de cada mapa, da maior para a menor, com a amostra. */
function banRates(count: number): BarChartBar[] {
  return MAPS.slice(0, count)
    .map((key, i) => ({
      group: "Taxa de ban",
      key,
      value: Math.max(0, 5 - Math.floor(i / 2)),
      total: 5 + (i % 3),
    }))
    .sort((a, b) => b.value / b.total - a.value / a.total);
}

const meta = {
  title: "Estado e conteúdo/BarChart",
  component: BarChart,
  args: {
    bars: maps(7),
    label: "Mapas jogados e banidos",
    categoryTitle: "Mapa",
    valueTitle: "Séries",
  },
  decorators: [
    (Story) => (
      <ChartPanel title="Mapas">
        <Story />
      </ChartPanel>
    ),
  ],
} satisfies Meta<typeof BarChart>;

export default meta;
type Story = StoryObj<typeof meta>;

/** Duas séries: barras agrupadas, com legenda. */
export const Default: Story = {};

/** Os 20 mapas: a altura cresce com as categorias. */
export const ManyCategories: Story = { args: { bars: maps(20) } };

/** Uma série só: barra simples, sem legenda. */
export const SingleSeries: Story = {
  args: {
    bars: maps(7).filter((bar) => bar.group === "Jogado"),
    label: "Mapas jogados",
  },
};

/** Em porcentagem: o eixo de 0 a 100% e a amostra no tooltip e na tabela. */
export const Percent: Story = {
  args: {
    bars: banRates(8),
    label: "Mapas mais banidos",
    valueTitle: "Taxa de ban",
    percent: true,
  },
};

/** Valores pequenos: só marcas inteiras no eixo. */
export const FewValues: Story = {
  args: {
    bars: [
      { group: "Jogado", key: "Awoken", value: 2 },
      { group: "Banido", key: "Awoken", value: 1 },
      { group: "Jogado", key: "Exile", value: 1 },
      { group: "Banido", key: "Exile", value: 0 },
    ],
  },
};

/** Clicar numa barra aplica o filtro dela (aqui, mostra o escolhido). */
export const Selectable: Story = {
  args: { bars: banRates(6), valueTitle: "Taxa de ban", percent: true },
  render: function Render(args) {
    const [selected, setSelected] = useState<string>();
    return (
      <>
        <BarChart {...args} onSelect={setSelected} />
        <p>Filtro: {selected ?? "nenhum"}</p>
      </>
    );
  },
};

export const Phone: Story = {
  args: { bars: maps(20) },
  globals: { viewport: { value: "phone" } },
};

/** O esqueleto, na altura que o gráfico vai ter. */
export const Skeleton: Story = {
  render: () => <BarChartSkeleton categories={7} grouped />,
};
