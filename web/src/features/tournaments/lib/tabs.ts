import type { components } from "@/shared/api/schema";
import type { AppSideNavIcon } from "@/shared/ui/app-side-nav-icons";
import type { SettingsSection } from "./settings-sections";
import { hasStarted } from "./status";

/**
 * O endereço de uma seção das Configurações do torneio (`base` é o do
 * torneio): Geral é o das Configurações; as outras, um nível abaixo
 * (`/settings/maps`).
 */
export function settingsHref(base: string, section: SettingsSection) {
  return section === "general"
    ? `${base}/settings`
    : `${base}/settings/${section}`;
}

type Status = components["schemas"]["TournamentStatus"];

export type TournamentTabKey =
  | "overview"
  | "bracket"
  | "standings"
  | "statistics"
  | "participants"
  | "teams"
  | "seeding"
  | "rules"
  | "tickets"
  | "audit"
  | "settings";

export type TournamentTab = { key: TournamentTabKey; href: string };

/** O ícone de cada seção no menu lateral. */
export const TAB_ICONS: Record<TournamentTabKey, AppSideNavIcon> = {
  overview: "overview",
  bracket: "bracket",
  standings: "ranking",
  statistics: "statistics",
  participants: "people",
  teams: "teams",
  seeding: "seeding",
  rules: "rules",
  tickets: "tickets",
  audit: "history",
  settings: "settings",
};

/**
 * As seções do torneio, uma coisa por seção: Visão geral, Chave (a partir do
 * início), Classificação (quando `standings`), Estatísticas (a partir do
 * início, para todos: mapas e campeões), Inscritos, Times (no torneio
 * de times, para todos) e Ordem da chave (só para a organização; depois de
 * iniciar, para consulta), as três depois de publicar, porque o rascunho não
 * tem inscritos; Regras e Chamados (sempre: o jogador vê os que abriu, a
 * organização todos), Auditoria e Configurações (só para a organização). O
 * que não se aplica não entra na lista.
 */
export function tournamentTabs(
  base: string,
  {
    status,
    standings,
    organizer,
    teams,
  }: {
    status: Status;
    standings: boolean;
    organizer: boolean;
    teams: boolean;
  },
): TournamentTab[] {
  const tab = (key: TournamentTabKey, path = `/${key}`) => ({
    key,
    href: `${base}${path}`,
  });
  return [
    tab("overview", ""),
    ...(hasStarted(status) ? [tab("bracket")] : []),
    ...(standings ? [tab("standings")] : []),
    ...(hasStarted(status) ? [tab("statistics")] : []),
    ...(status === "draft"
      ? []
      : [
          tab("participants"),
          ...(teams ? [tab("teams")] : []),
          ...(organizer ? [tab("seeding")] : []),
        ]),
    tab("rules"),
    tab("tickets"),
    ...(organizer ? [tab("audit"), tab("settings")] : []),
  ];
}
