import type { Meta, StoryObj } from "@storybook/nextjs-vite";

import { ChartPanel } from "./chart-panel";
import { RateRing, RateRings, RateRingsSkeleton } from "./rate-ring";

const meta = {
  title: "Estado e conteúdo/RateRing",
  component: RateRing,
  args: { label: "Taxa de ban", count: 3, total: 5, detail: "3 de 5 séries" },
} satisfies Meta<typeof RateRing>;

export default meta;
type Story = StoryObj<typeof meta>;

/** Um anel só. */
export const Default: Story = {};

/** Os números de um mapa filtrado, quatro numa linha. */
export const Row: Story = {
  render: () => (
    <ChartPanel title="Blood Covenant">
      <RateRings>
        <RateRing
          label="Taxa de ban"
          count={3}
          total={5}
          detail="3 de 5 séries"
        />
        <RateRing
          label="Taxa de escolha"
          count={1}
          total={5}
          detail="1 de 5 séries"
        />
        <RateRing label="Decisivo" count={1} total={5} detail="1 de 5 séries" />
        <RateRing
          label="Vence quem escolhe"
          count={2}
          total={2}
          detail="2 de 2 partidas"
        />
      </RateRings>
    </ChartPanel>
  ),
};

/** Sem amostra: o traço no meio. */
export const NoSample: Story = {
  args: { count: 0, total: 0, detail: undefined },
};

export const Phone: Story = {
  render: Row.render,
  globals: { viewport: { value: "phone" } },
};

export const Skeleton: Story = {
  render: () => <RateRingsSkeleton count={4} />,
};
