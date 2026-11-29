import type { Meta, StoryObj } from "@storybook/nextjs-vite";

import { ChartPanel } from "./chart-panel";
import { DonutChart, DonutChartSkeleton } from "./donut-chart";

const meta = {
  title: "Estado e conteúdo/DonutChart",
  component: DonutChart,
  args: {
    label: "Placares das séries",
    centerLabel: "Séries",
    categoryTitle: "Placar",
    slices: [
      { group: "2–0", value: 7 },
      { group: "2–1", value: 5 },
    ],
  },
  decorators: [
    (Story) => (
      <ChartPanel title="Placares">
        <Story />
      </ChartPanel>
    ),
  ],
} satisfies Meta<typeof DonutChart>;

export default meta;
type Story = StoryObj<typeof meta>;

/** Os placares das séries md3. */
export const Default: Story = {};

/** Os campeões de um jogador: os 5 mais e "Outros", em cinza. */
export const TopFiveAndOthers: Story = {
  args: {
    label: "Campeões que joga",
    centerLabel: "Partidas",
    categoryTitle: "Campeão",
    slices: [
      { group: "Ranger", value: 9 },
      { group: "Galena", value: 6 },
      { group: "Nyx", value: 4 },
      { group: "Anarki", value: 3 },
      { group: "Sorlag", value: 2 },
      { group: "Outros", value: 4 },
    ],
    tones: { Outros: "neutral" },
  },
};

export const Phone: Story = {
  args: TopFiveAndOthers.args,
  globals: { viewport: { value: "phone" } },
};

export const Skeleton: Story = {
  render: () => <DonutChartSkeleton />,
};
