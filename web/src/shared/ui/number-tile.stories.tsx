import type { Meta, StoryObj } from "@storybook/nextjs-vite";

import { NumberTile, NumberTiles } from "./number-tile";

const meta = {
  title: "Estado e conteúdo/NumberTile",
  component: NumberTile,
  args: { label: "Séries", value: "24", detail: "2 por W.O." },
  render: (args) => (
    <NumberTiles label="Resumo">
      <NumberTile {...args} />
    </NumberTiles>
  ),
} satisfies Meta<typeof NumberTile>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Default: Story = {};

/** Sem contexto: só o rótulo e o número. */
export const WithoutDetail: Story = { args: { detail: undefined } };

/** Quatro lado a lado, como no resumo das estatísticas. */
export const Row: Story = {
  render: () => (
    <NumberTiles label="Resumo">
      <NumberTile label="Séries" value="24" detail="Placar mais comum: 2–1" />
      <NumberTile label="Partidas" value="61" detail="2 séries por W.O." />
      <NumberTile
        label="Até a última partida"
        value="38%"
        detail="3 de 8 séries"
      />
      <NumberTile label="Viradas" value="25%" detail="2 de 8 séries" />
    </NumberTiles>
  ),
};

export const Phone: Story = {
  ...Row,
  globals: { viewport: { value: "phone" } },
};
