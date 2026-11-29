import type { Meta, StoryObj } from "@storybook/nextjs-vite";

import { BarChart } from "./bar-chart";
import { ChartGrid } from "./chart-grid";
import { ChartPanel } from "./chart-panel";
import { DonutChart } from "./donut-chart";
import { RateRing, RateRings } from "./rate-ring";
import { Section } from "./section";
import { StackedBarChart } from "./stacked-bar-chart";

const banned = [
  { group: "Taxa de ban", key: "Awoken", value: 4, total: 5 },
  { group: "Taxa de ban", key: "Corrupted Keep", value: 3, total: 5 },
  { group: "Taxa de ban", key: "Molten Falls", value: 2, total: 6 },
  { group: "Taxa de ban", key: "Blood Covenant", value: 1, total: 6 },
];

const picked = [
  { group: "Taxa de escolha", key: "Blood Covenant", value: 4, total: 6 },
  { group: "Taxa de escolha", key: "Ruins of Sarnath", value: 3, total: 6 },
  { group: "Taxa de escolha", key: "Awoken", value: 1, total: 5 },
];

const meta = {
  title: "Estado e conteúdo/ChartPanel",
  component: ChartPanel,
  args: { title: "Mapas mais banidos" },
} satisfies Meta<typeof ChartPanel>;

export default meta;
type Story = StoryObj<typeof meta>;

/** O título e o gráfico. */
export const Default: Story = {
  render: (args) => (
    <ChartPanel {...args}>
      <BarChart
        label="Mapas mais banidos"
        categoryTitle="Mapa"
        valueTitle="Taxa de ban"
        percent
        bars={banned}
      />
    </ChartPanel>
  ),
};

/** Sem ninguém com o mínimo: a frase no lugar do gráfico. */
export const Empty: Story = {
  args: {
    title: "Vence quem escolhe",
    subtitle: "Com 5 mapas ou mais",
    empty: "Nenhum mapa com 5 partidas ou mais.",
  },
};

/** Uma seção da página: dois por linha, um em coluna estreita. */
export const Grid: Story = {
  render: () => (
    <Section title="Mapas">
      <ChartGrid>
        <ChartPanel title="Mais banidos">
          <BarChart
            label="Mapas mais banidos"
            categoryTitle="Mapa"
            valueTitle="Taxa de ban"
            percent
            bars={banned}
          />
        </ChartPanel>
        <ChartPanel title="Mais escolhidos">
          <BarChart
            label="Mapas mais escolhidos"
            categoryTitle="Mapa"
            valueTitle="Taxa de escolha"
            percent
            bars={picked}
          />
        </ChartPanel>
        <ChartPanel title="Placares">
          <DonutChart
            label="Placares das séries"
            centerLabel="Séries"
            categoryTitle="Placar"
            slices={[
              { group: "2–0", value: 7 },
              { group: "2–1", value: 5 },
            ]}
          />
        </ChartPanel>
        <ChartPanel title="Vence quem escolhe" subtitle="Com 5 mapas ou mais">
          <StackedBarChart
            label="Vence quem escolhe"
            categoryTitle="Mapa"
            valueTitle="Partidas"
            tones={{ Venceu: "positive", Perdeu: "negative" }}
            bars={[
              { group: "Venceu", key: "Blood Covenant", value: 4 },
              { group: "Perdeu", key: "Blood Covenant", value: 1 },
              { group: "Venceu", key: "Awoken", value: 2 },
              { group: "Perdeu", key: "Awoken", value: 3 },
            ]}
          />
        </ChartPanel>
        <ChartPanel title="Blood Covenant" wide>
          <RateRings>
            <RateRing label="Taxa de ban" count={1} total={6} />
            <RateRing label="Taxa de escolha" count={4} total={6} />
            <RateRing label="Decisivo" count={1} total={6} />
            <RateRing label="Vence quem escolhe" count={4} total={5} />
          </RateRings>
        </ChartPanel>
      </ChartGrid>
    </Section>
  ),
};

export const GridPhone: Story = {
  render: Grid.render,
  globals: { viewport: { value: "phone" } },
};
