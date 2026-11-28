import type { Meta, StoryObj } from "@storybook/nextjs-vite";

import { AppFooter } from "./app-footer";
import { Link } from "./link";

const meta = {
  title: "Página/AppFooter",
  component: AppFooter,
  parameters: {
    layout: "fullscreen",
    nextjs: { navigation: { pathname: "/arena-brasil/copa-de-duelo" } },
  },
} satisfies Meta<typeof AppFooter>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Default: Story = {};

/** Com os links do site, à direita do idioma. */
export const WithLinks: Story = {
  args: {
    children: (
      <>
        <Link href="/terms" size="sm">
          Termos de uso
        </Link>
        <Link href="/privacy" size="sm">
          Política de privacidade
        </Link>
      </>
    ),
  },
};

/** Os links ganham a altura de toque, e os do site descem. */
export const Phone: Story = {
  ...WithLinks,
  globals: { viewport: { value: "phone", isRotated: false } },
};
