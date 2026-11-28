"use client";

import { Settings } from "@carbon/icons-react";
import type { ReactNode } from "react";

import { usePathname } from "@/i18n/navigation";
import { AppSideNav } from "@/shared/ui/app-side-nav";
import { AppSideNavLink } from "@/shared/ui/app-side-nav-link";
import { SideNavDivider, SideNavMenu } from "@/shared/ui/carbon/ui-shell";
import type { SettingsSection } from "../lib/settings-sections";
import { settingsHref, TAB_ICONS } from "../lib/tabs";
import { type NavTab, useTournamentNav } from "./tournament-nav-context";

type Item = { slug: string; header: ReactNode; tabs: NavTab[] };

type Props = {
  tenant: string;
  /** O nome do menu, para o leitor de tela ("Menu do torneio"). */
  label: string;
  /** A volta à comunidade. */
  back: { href: string; label: string };
  items: Item[];
  /** As seções das Configurações, na ordem, com o nome de cada uma. */
  settingsSections: { section: SettingsSection; label: string }[];
  /** O menu da comunidade, fora de um torneio. */
  children: ReactNode;
};

const SETTINGS = /\/settings$/;
const AUDIT = /\/audit$/;

/**
 * Troca o menu da comunidade pelo do torneio quando o endereço é de um (a
 * seção dele ou a partida). As seções são as da página, quando ela já disse
 * quais são; senão, as da lista. As ferramentas da organização (Auditoria e
 * Configurações) ficam depois de um divisor, e Configurações se desdobra nas
 * seções dela (o segundo nível do menu), aberta quando o endereço é de uma.
 */
export function TournamentSideNavSwitch({
  tenant,
  label,
  back,
  items,
  settingsSections,
  children,
}: Props) {
  const pathname = usePathname();
  const { current } = useTournamentNav();
  const item = items.find((x) => x.slug === pathname.split("/")[2]);
  // A navegação do cliente para `/` (o início, que o proxy reescreve) não
  // desmonta o layout da comunidade: fora dela, nenhum menu.
  if (pathname.split("/")[1] !== tenant) return null;
  if (!item) return children;

  const base = `/${tenant}/${item.slug}`;
  const tabs = current?.slug === item.slug ? current.tabs : item.tabs;
  const link = (tab: NavTab) => (
    <AppSideNavLink
      key={tab.href}
      href={tab.href}
      // A Visão geral é o endereço do torneio, prefixo das outras.
      match={tab.href === base ? "exact" : "prefix"}
      icon={TAB_ICONS[tab.key]}
    >
      {tab.label}
    </AppSideNavLink>
  );
  const main = tabs.filter(
    (tab) => !SETTINGS.test(tab.href) && !AUDIT.test(tab.href),
  );
  const audit = tabs.find((tab) => AUDIT.test(tab.href));
  const settings = tabs.find((tab) => SETTINGS.test(tab.href));
  const inSettings =
    settings !== undefined &&
    (pathname === settings.href || pathname.startsWith(`${settings.href}/`));

  return (
    <AppSideNav label={label} back={back} header={item.header}>
      {main.map(link)}
      {(audit || settings) && <SideNavDivider />}
      {audit && link(audit)}
      {settings && (
        <SideNavMenu
          // Outro torneio, outro menu: abre de novo conforme o endereço.
          key={item.slug}
          title={settings.label}
          renderIcon={Settings}
          defaultExpanded={inSettings}
        >
          {settingsSections.map(({ section, label: sectionLabel }) => {
            const href = settingsHref(base, section);
            return (
              <AppSideNavLink
                key={section}
                href={href}
                // Geral é o endereço das Configurações, prefixo das outras.
                match={section === "general" ? "exact" : "prefix"}
                inMenu
              >
                {sectionLabel}
              </AppSideNavLink>
            );
          })}
        </SideNavMenu>
      )}
    </AppSideNav>
  );
}
