import type { Meta, StoryObj } from "@storybook/nextjs-vite";

import { ButtonLink } from "./button-link";
import { TaskNotice } from "./task-notice";
import { TaskNoticeList } from "./task-notice-list";

const tasks = [
  <TaskNotice
    key="contest"
    kind="warning"
    title="P4 contestou o envio de P2"
    meta="Série 3, partida 2 · há 5 minutos"
    action={
      <ButtonLink href="/copa/matches/wb-1-3" kind="ghost" size="sm">
        Abrir série
      </ButtonLink>
    }
  />,
  <TaskNotice
    key="respond"
    kind="info"
    title="Partida 2 enviada por P4"
    meta="Responda até 21:40"
    action={
      <ButtonLink href="/copa/matches/wb-1-1" kind="ghost" size="sm">
        Abrir série
      </ButtonLink>
    }
  />,
];

const meta = {
  title: "Estado e conteúdo/TaskNoticeList",
  component: TaskNoticeList,
  args: { label: "Esperando você", children: tasks },
  argTypes: { children: { control: false } },
} satisfies Meta<typeof TaskNoticeList>;

export default meta;
type Story = StoryObj<typeof meta>;

/** Na página: o botão à direita do texto do `md` para cima. */
export const Default: Story = {};

/** Numa coluna estreita (o painel do sininho, 256px): o botão embaixo. */
export const Stacked: Story = {
  args: { stacked: true },
  decorators: [
    (Story) => (
      <div style={{ inlineSize: "16rem" }}>
        <Story />
      </div>
    ),
  ],
};
