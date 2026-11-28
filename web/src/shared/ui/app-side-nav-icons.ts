import {
  ChartColumn,
  Chat,
  Dashboard,
  DecisionTree,
  Devices,
  Download,
  Events,
  Forum,
  Group,
  ListNumbered,
  Login,
  Notification,
  Policy,
  RecentlyViewed,
  Security,
  Settings,
  SortAscending,
  Trophy,
  UserIdentification,
  UserMultiple,
  UserProfile,
} from "@carbon/icons-react";

/**
 * Os ícones dos itens de primeiro nível do menu lateral, por nome: o Server
 * Component que monta o menu não pode passar o componente do ícone ao
 * `AppSideNavLink`, que é de cliente, e passa o nome. Um nome por ideia, o
 * mesmo em todos os menus (Auditoria e Atividade são `history`; Ranking e
 * Classificação, `ranking`); o `UserMultiple` é "comunidades", como no
 * cabeçalho.
 */
export const SIDE_NAV_ICONS = {
  accounts: UserIdentification,
  bracket: DecisionTree,
  communities: UserMultiple,
  data: Download,
  feedback: Chat,
  history: RecentlyViewed,
  logins: Login,
  notifications: Notification,
  overview: Dashboard,
  people: Events,
  profile: UserProfile,
  ranking: ListNumbered,
  rules: Policy,
  security: Security,
  seeding: SortAscending,
  sessions: Devices,
  settings: Settings,
  statistics: ChartColumn,
  teams: Group,
  tickets: Forum,
  tournaments: Trophy,
} as const;

export type AppSideNavIcon = keyof typeof SIDE_NAV_ICONS;
