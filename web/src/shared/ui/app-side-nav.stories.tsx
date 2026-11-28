import { Settings } from "@carbon/icons-react";
import type { Meta, StoryObj } from "@storybook/nextjs-vite";

import { AppHeader } from "./app-header";
import { AppShell } from "./app-shell";
import { AppSideNav } from "./app-side-nav";
import { AppSideNavLink } from "./app-side-nav-link";
import { AppSideNavTitle } from "./app-side-nav-title";
import { SideNavDivider, SideNavMenu } from "./carbon/ui-shell";

const meta = {
  title: "Página/AppSideNav",
  component: AppSideNav,
  parameters: {
    layout: "fullscreen",
    // O menu é fixo, abaixo da barra.
    docs: { story: { inline: false, height: "560px" } },
  },
  decorators: [
    (Story) => (
      <AppShell>
        <AppHeader
          name="Telefrag"
          skipLabel="Pular para o conteúdo"
          menuLabels={{ open: "Abrir o menu", close: "Fechar o menu" }}
        >
          {null}
        </AppHeader>
        <Story />
      </AppShell>
    ),
  ],
} satisfies Meta<typeof AppSideNav>;

export default meta;
type Story = StoryObj<typeof meta>;

/** O menu de uma área (a comunidade): o topo e as seções. */
export const Area: Story = {
  args: {
    label: "Menu da comunidade",
    header: (
      <AppSideNavTitle kind="Comunidade" name="Arena Sul" detail="Dono" />
    ),
    children: (
      <>
        <AppSideNavLink href="/arena-sul" match="exact" icon="tournaments">
          Torneios
        </AppSideNavLink>
        <AppSideNavLink href="/arena-sul/ranking" icon="ranking">
          Ranking
        </AppSideNavLink>
        <AppSideNavLink href="/arena-sul/members" icon="people">
          Membros
        </AppSideNavLink>
        <AppSideNavLink href="/arena-sul/settings" icon="settings">
          Configurações
        </AppSideNavLink>
      </>
    ),
  },
};

/**
 * Um endereço dentro de outro link com o próprio item: com `except`, Membros
 * não fica marcado no perfil de quem vê, que é "Seu perfil".
 */
export const Except: Story = {
  parameters: {
    nextjs: { navigation: { pathname: "/arena-sul/members/7" } },
  },
  args: {
    label: "Menu da comunidade",
    header: (
      <AppSideNavTitle kind="Comunidade" name="Arena Sul" detail="Jogador" />
    ),
    children: (
      <>
        <AppSideNavLink href="/arena-sul" match="exact" icon="tournaments">
          Torneios
        </AppSideNavLink>
        <AppSideNavLink
          href="/arena-sul/members"
          except="/arena-sul/members/7"
          icon="people"
        >
          Membros
        </AppSideNavLink>
        <AppSideNavLink href="/arena-sul/members/7" icon="profile">
          Seu perfil
        </AppSideNavLink>
      </>
    ),
  },
};

/**
 * Dentro de um item da área (o torneio): a volta no topo, um grupo à parte
 * depois do divisor e o segundo nível num `SideNavMenu`.
 */
export const Item: Story = {
  args: {
    label: "Menu do torneio",
    back: { href: "/arena-sul", label: "Arena Sul" },
    header: (
      <AppSideNavTitle
        kind="Torneio"
        name="Copa Arena Sul de Duelo, temporada de primavera"
        detail="Em andamento"
      />
    ),
    children: (
      <>
        <AppSideNavLink href="/arena-sul/copa" match="exact" icon="overview">
          Visão geral
        </AppSideNavLink>
        <AppSideNavLink href="/arena-sul/copa/bracket" icon="bracket">
          Chave
        </AppSideNavLink>
        <AppSideNavLink href="/arena-sul/copa/participants" icon="people">
          Inscritos
        </AppSideNavLink>
        <SideNavDivider />
        <SideNavMenu
          title="Configurações"
          renderIcon={Settings}
          defaultExpanded
        >
          <AppSideNavLink href="/arena-sul/copa/settings" match="exact" inMenu>
            Geral
          </AppSideNavLink>
          <AppSideNavLink href="/arena-sul/copa/settings/maps" inMenu>
            Mapas
          </AppSideNavLink>
        </SideNavMenu>
      </>
    ),
  },
};

/** No celular, o menu abre pelo botão do cabeçalho, por cima da página. */
export const Phone: Story = {
  ...Area,
  globals: { viewport: { value: "phone" } },
};
