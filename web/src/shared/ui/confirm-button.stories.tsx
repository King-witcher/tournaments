import { Play, TrashCan } from "@carbon/icons-react";
import type { Meta, StoryObj } from "@storybook/nextjs-vite";
import { expect, fn, screen, userEvent, within } from "storybook/test";

import { Stack } from "./carbon/stack";
import { ConfirmButton } from "./confirm-button";

const meta = {
  title: "Ação/ConfirmButton",
  component: ConfirmButton,
  args: {
    children: "Excluir torneio",
    question: "O torneio e todas as séries serão apagados.",
    onConfirm: fn(),
  },
  argTypes: {
    kind: {
      control: "select",
      options: [
        "primary",
        "secondary",
        "tertiary",
        "ghost",
        "danger",
        "danger--tertiary",
        "danger--ghost",
      ],
    },
    size: { control: "inline-radio", options: ["sm", "md", "lg"] },
    onConfirm: { control: false },
    renderIcon: { control: false },
    question: { control: "text" },
    title: { control: "text" },
  },
} satisfies Meta<typeof ConfirmButton>;

export default meta;
type Story = StoryObj<typeof meta>;

/** Destrutivo por padrão: gatilho `danger--tertiary` e Modal com o primário vermelho. */
export const Destructive: Story = {};

export const WithIcon: Story = { args: { renderIcon: TrashCan } };

/** Só o ícone, com o alvo na dica: o item de uma lista (a captura de tela anexada). */
export const IconOnly: Story = {
  args: {
    renderIcon: TrashCan,
    iconLabel: "Remover a captura de tela 2",
    children: "Remover",
  },
};

/** Para o que só avança: gatilho `tertiary` e Modal sem o vermelho. */
export const Advancing: Story = {
  args: {
    destructive: false,
    children: "Iniciar torneio",
    question: "As inscrições se encerram e a chave é gerada.",
    renderIcon: Play,
  },
};

/** Grave e raro: o primário só libera depois de digitar o texto. */
export const ConfirmSlug: Story = {
  args: {
    confirmSlug: "copa-telefrag",
    children: "Transferir posse",
    question: "A comunidade passa a ser da outra pessoa e você perde a posse.",
  },
};

export const CustomTitle: Story = {
  args: { title: "Excluir este torneio?", children: "Excluir" },
};

export const Disabled: Story = { args: { disabled: true } };

/** Enquanto a ação roda, ignora o clique e mostra o indicador. */
export const Pending: Story = { args: { pending: true } };

/** Clica no botão para mostrar o Modal de confirmação aberto. */
export const ModalOpen: Story = {
  parameters: {
    layout: "fullscreen",
    docs: { story: { inline: false, height: "500px" } },
  },
  play: async ({ canvasElement }) => {
    await userEvent.click(within(canvasElement).getByRole("button"));
    await expect(await screen.findByRole("dialog")).toBeVisible();
  },
};

/** Com `confirmSlug`, o Modal aberto pede o texto digitado. */
export const ModalOpenSlug: Story = {
  args: ConfirmSlug.args,
  parameters: ModalOpen.parameters,
  play: ModalOpen.play,
};

/** Com `details`, o Modal mais largo mostra o que vai valer (a revisão antes de publicar). */
export const ModalOpenDetails: Story = {
  args: {
    destructive: false,
    children: "Publicar e abrir inscrições",
    question: "As inscrições abrem e a comunidade passa a ver o torneio.",
    details: <p>Duelo · 16 vagas · Eliminação dupla · Veto de mapas</p>,
  },
  parameters: ModalOpen.parameters,
  play: ModalOpen.play,
};

/** Os gatilhos de cada tipo e estado, para comparar. */
export const Triggers: Story = {
  render: (args) => (
    <Stack orientation="horizontal" gap={3}>
      <ConfirmButton {...args}>Excluir</ConfirmButton>
      <ConfirmButton {...args} destructive={false}>
        Publicar
      </ConfirmButton>
      <ConfirmButton {...args} disabled>
        Desabilitado
      </ConfirmButton>
      <ConfirmButton {...args} pending>
        Pendente
      </ConfirmButton>
    </Stack>
  ),
};
