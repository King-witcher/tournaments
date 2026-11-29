import type { Meta, StoryObj } from "@storybook/nextjs-vite";

import {
  LineChart,
  type LineChartIndexPoint,
  type LineChartLabelPoint,
  type LineChartTimePoint,
} from "./line-chart";

/** 40 mapas, um por dia, subindo e descendo em volta de 1500. */
function rating(count: number): LineChartTimePoint[] {
  let value = 1500;
  return Array.from({ length: count }, (_, i) => {
    value += i % 3 === 0 ? -24 : 31 - i;
    const date = new Date(Date.UTC(2026, 9, 1 + i, 21)).toISOString();
    return { group: "Rating", date, value };
  });
}

/** Os pontos acumulados de dois jogadores, rodada a rodada. */
function rounds(count: number): LineChartIndexPoint[] {
  return ["Ana", "Bruno"].flatMap((group, g) => {
    let value = 0;
    return Array.from({ length: count }, (_, i) => {
      value += (i + g) % 3 === 0 ? 0 : 3 - g;
      return { group, key: i + 1, value };
    });
  });
}

const STAGES: LineChartLabelPoint[] = [
  { group: "Média de frags", key: "Grupos", value: 18 },
  { group: "Média de frags", key: "Quartas de final", value: 22 },
  { group: "Média de frags", key: "Semifinal", value: 21 },
  { group: "Média de frags", key: "Final", value: 25 },
];

const meta = {
  title: "Estado e conteúdo/LineChart",
  component: LineChart,
  args: {
    points: rating(40),
    label: "Rating ao longo do tempo",
    valueTitle: "Rating",
  },
} satisfies Meta<typeof LineChart>;

export default meta;
type Story = StoryObj<typeof meta>;

/** O eixo do tempo, o padrão. */
export const Default: Story = {};

/** Poucos pontos: os primeiros mapas de alguém. */
/** Com a barra de ferramentas: a tabela e a exportação. */
export const WithToolbar: Story = { args: { toolbar: true } };

export const FewPoints: Story = { args: { points: rating(3) } };

/** Eixo de contagem (`index`): só inteiros nas marcas; duas séries, com legenda. */
export const IndexAxis: Story = {
  args: {
    axis: { kind: "index", title: "Rodada" },
    points: rounds(7),
    label: "Pontos por rodada",
    valueTitle: "Pontos",
  },
};

/** Eixo de nomes (`labels`): as categorias na ordem da lista. */
export const LabelsAxis: Story = {
  args: {
    axis: { kind: "labels", title: "Fase" },
    points: STAGES,
    label: "Média de frags por fase",
    valueTitle: "Frags",
  },
};

export const Phone: Story = {
  globals: { viewport: { value: "phone" } },
};
