"use client";

import { UserAvatar } from "@carbon/icons-react";
import { useTranslations } from "next-intl";

import { type Href, Link as IntlLink } from "@/i18n/navigation";
import { Avatar } from "./avatar";
import { InlineLoading } from "./carbon/inline-loading";
import { SwitcherDivider, SwitcherItem } from "./carbon/ui-shell";
import { HeaderPanelAction } from "./header-panel-action";
import { HeaderSwitcher } from "./header-switcher";
import { ThemeSwitcher } from "./theme-switcher";
import styles from "./user-panel.module.scss";

export type UserPanelItem = (
  | { label: string; href: Href }
  | { label: string; onSelect: () => void; pending?: boolean }
) & {
  /**
   * Classe do item (o `<li>`): o que só existe numa largura, como "Enviar
   * feedback", que no celular sai da barra e vem para o painel.
   */
  className?: string;
};

type Props = {
  /** Nome da ação: "Conta de Fulano", ou "Entrar ou criar conta" sem sessão. */
  label: string;
  /**
   * Com sessão: o nome na barra (cortado) e no topo do painel (inteiro,
   * quebrando a linha se for longo).
   */
  name?: string;
  avatarSrc?: string | null;
  items: UserPanelItem[];
};

/**
 * O SwitcherItem repassa `as` ao Link do UI Shell (que o aceita), mas o tipo
 * dele não declara `as` e tipa `href` como string.
 */
function asIntlLink(href: Href) {
  return { as: IntlLink, href } as unknown as { href: string };
}

/**
 * O lugar da pessoa no cabeçalho: avatar (ou o ícone de usuário) e, com
 * sessão, o nome, que abrem um painel com os itens (Conta e Sair; sem
 * sessão, Entrar e Criar conta) e, no fim, o tema de cor, que vale com ou sem
 * sessão. Na barra o nome longo termina em reticências (no celular, mais
 * cedo); no painel ele aparece inteiro. Os itens vêm de `features/auth`.
 */
export function UserPanel({ label, name, avatarSrc, items }: Props) {
  const t = useTranslations("Common");
  return (
    <HeaderPanelAction
      label={label}
      text={name}
      icon={
        avatarSrc ? (
          <Avatar src={avatarSrc} name={name} size="sm" />
        ) : (
          <UserAvatar size={20} />
        )
      }
    >
      {name && <p className={styles.name}>{name}</p>}
      <HeaderSwitcher label={label}>
        {items.map((item) =>
          "href" in item ? (
            <SwitcherItem
              key={item.label}
              className={item.className}
              {...asIntlLink(item.href)}
              aria-label={item.label}
            >
              {item.label}
            </SwitcherItem>
          ) : (
            <SwitcherItem
              key={item.label}
              className={item.className}
              {...({ as: "button", type: "button" } as object)}
              aria-label={item.label}
              aria-disabled={item.pending || undefined}
              aria-busy={item.pending || undefined}
              onClick={() => {
                if (!item.pending) item.onSelect();
              }}
            >
              {item.pending ? (
                <InlineLoading
                  status="active"
                  description={item.label}
                  iconDescription={t("loading")}
                />
              ) : (
                item.label
              )}
            </SwitcherItem>
          ),
        )}
        {/* Dentro do Switcher, como no Carbon: é um <li>. */}
        <SwitcherDivider />
      </HeaderSwitcher>
      <ThemeSwitcher />
    </HeaderPanelAction>
  );
}
