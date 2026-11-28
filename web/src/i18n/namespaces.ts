/**
 * Os textos ficam em `messages/<idioma>/<Namespace>.json`, um arquivo por
 * namespace de primeiro nível (o primeiro argumento de `useTranslations` e
 * `getTranslations`), para cada fluxo de telas mexer só nos seus.
 *
 * Namespace novo: crie o arquivo nos três idiomas e acrescente uma linha em
 * cada lista abaixo, em ordem alfabética. Os tipos do next-intl saem de `pt`;
 * `es` e `en` precisam ter as mesmas chaves (falta de chave é erro de
 * compilação). Os imports são estáticos (nada de fs em runtime) e cada
 * arquivo vira um módulo à parte, carregado só no servidor. O que vai ao
 * navegador: `clientMessages`, no fim.
 */

import type { IntlConfig, NamespaceKeys, NestedKeyOf } from "next-intl";

const pt = {
  Account: () => import("../../messages/pt/Account.json"),
  Admin: () => import("../../messages/pt/Admin.json"),
  Admission: () => import("../../messages/pt/Admission.json"),
  ApiErrors: () => import("../../messages/pt/ApiErrors.json"),
  Audit: () => import("../../messages/pt/Audit.json"),
  Auth: () => import("../../messages/pt/Auth.json"),
  Bracket: () => import("../../messages/pt/Bracket.json"),
  Common: () => import("../../messages/pt/Common.json"),
  DataExport: () => import("../../messages/pt/DataExport.json"),
  Discord: () => import("../../messages/pt/Discord.json"),
  Errors: () => import("../../messages/pt/Errors.json"),
  Feedback: () => import("../../messages/pt/Feedback.json"),
  Home: () => import("../../messages/pt/Home.json"),
  Images: () => import("../../messages/pt/Images.json"),
  Invite: () => import("../../messages/pt/Invite.json"),
  Landing: () => import("../../messages/pt/Landing.json"),
  Legal: () => import("../../messages/pt/Legal.json"),
  Lifecycle: () => import("../../messages/pt/Lifecycle.json"),
  LocaleSwitcher: () => import("../../messages/pt/LocaleSwitcher.json"),
  Locales: () => import("../../messages/pt/Locales.json"),
  Login: () => import("../../messages/pt/Login.json"),
  Match: () => import("../../messages/pt/Match.json"),
  Member: () => import("../../messages/pt/Member.json"),
  Metadata: () => import("../../messages/pt/Metadata.json"),
  Nav: () => import("../../messages/pt/Nav.json"),
  NewTenant: () => import("../../messages/pt/NewTenant.json"),
  NewTournament: () => import("../../messages/pt/NewTournament.json"),
  NotFound: () => import("../../messages/pt/NotFound.json"),
  Notifications: () => import("../../messages/pt/Notifications.json"),
  Organizing: () => import("../../messages/pt/Organizing.json"),
  Participants: () => import("../../messages/pt/Participants.json"),
  Screenshots: () => import("../../messages/pt/Screenshots.json"),
  RatingGuide: () => import("../../messages/pt/RatingGuide.json"),
  Ratings: () => import("../../messages/pt/Ratings.json"),
  Roles: () => import("../../messages/pt/Roles.json"),
  Signup: () => import("../../messages/pt/Signup.json"),
  Stages: () => import("../../messages/pt/Stages.json"),
  Statistics: () => import("../../messages/pt/Statistics.json"),
  Team: () => import("../../messages/pt/Team.json"),
  Tenant: () => import("../../messages/pt/Tenant.json"),
  ThemeSwitcher: () => import("../../messages/pt/ThemeSwitcher.json"),
  Tickets: () => import("../../messages/pt/Tickets.json"),
  Tournament: () => import("../../messages/pt/Tournament.json"),
  TournamentForm: () => import("../../messages/pt/TournamentForm.json"),
  TournamentSettings: () => import("../../messages/pt/TournamentSettings.json"),
  TournamentStatus: () => import("../../messages/pt/TournamentStatus.json"),
  Tournaments: () => import("../../messages/pt/Tournaments.json"),
  VetoRoom: () => import("../../messages/pt/VetoRoom.json"),
};

/** O conteúdo de cada namespace, em português (a referência dos tipos). */
export type Messages = {
  [N in keyof typeof pt]: Awaited<ReturnType<(typeof pt)[N]>>["default"];
};

type Loaders = {
  [N in keyof Messages]: () => Promise<{ default: Messages[N] }>;
};

const es: Loaders = {
  Account: () => import("../../messages/es/Account.json"),
  Admin: () => import("../../messages/es/Admin.json"),
  Admission: () => import("../../messages/es/Admission.json"),
  ApiErrors: () => import("../../messages/es/ApiErrors.json"),
  Audit: () => import("../../messages/es/Audit.json"),
  Auth: () => import("../../messages/es/Auth.json"),
  Bracket: () => import("../../messages/es/Bracket.json"),
  Common: () => import("../../messages/es/Common.json"),
  DataExport: () => import("../../messages/es/DataExport.json"),
  Discord: () => import("../../messages/es/Discord.json"),
  Errors: () => import("../../messages/es/Errors.json"),
  Feedback: () => import("../../messages/es/Feedback.json"),
  Home: () => import("../../messages/es/Home.json"),
  Images: () => import("../../messages/es/Images.json"),
  Invite: () => import("../../messages/es/Invite.json"),
  Landing: () => import("../../messages/es/Landing.json"),
  Legal: () => import("../../messages/es/Legal.json"),
  Lifecycle: () => import("../../messages/es/Lifecycle.json"),
  LocaleSwitcher: () => import("../../messages/es/LocaleSwitcher.json"),
  Locales: () => import("../../messages/es/Locales.json"),
  Login: () => import("../../messages/es/Login.json"),
  Match: () => import("../../messages/es/Match.json"),
  Member: () => import("../../messages/es/Member.json"),
  Metadata: () => import("../../messages/es/Metadata.json"),
  Nav: () => import("../../messages/es/Nav.json"),
  NewTenant: () => import("../../messages/es/NewTenant.json"),
  NewTournament: () => import("../../messages/es/NewTournament.json"),
  NotFound: () => import("../../messages/es/NotFound.json"),
  Notifications: () => import("../../messages/es/Notifications.json"),
  Organizing: () => import("../../messages/es/Organizing.json"),
  Participants: () => import("../../messages/es/Participants.json"),
  Screenshots: () => import("../../messages/es/Screenshots.json"),
  RatingGuide: () => import("../../messages/es/RatingGuide.json"),
  Ratings: () => import("../../messages/es/Ratings.json"),
  Roles: () => import("../../messages/es/Roles.json"),
  Signup: () => import("../../messages/es/Signup.json"),
  Stages: () => import("../../messages/es/Stages.json"),
  Statistics: () => import("../../messages/es/Statistics.json"),
  Team: () => import("../../messages/es/Team.json"),
  Tenant: () => import("../../messages/es/Tenant.json"),
  ThemeSwitcher: () => import("../../messages/es/ThemeSwitcher.json"),
  Tickets: () => import("../../messages/es/Tickets.json"),
  Tournament: () => import("../../messages/es/Tournament.json"),
  TournamentForm: () => import("../../messages/es/TournamentForm.json"),
  TournamentSettings: () => import("../../messages/es/TournamentSettings.json"),
  TournamentStatus: () => import("../../messages/es/TournamentStatus.json"),
  Tournaments: () => import("../../messages/es/Tournaments.json"),
  VetoRoom: () => import("../../messages/es/VetoRoom.json"),
};

const en: Loaders = {
  Account: () => import("../../messages/en/Account.json"),
  Admin: () => import("../../messages/en/Admin.json"),
  Admission: () => import("../../messages/en/Admission.json"),
  ApiErrors: () => import("../../messages/en/ApiErrors.json"),
  Audit: () => import("../../messages/en/Audit.json"),
  Auth: () => import("../../messages/en/Auth.json"),
  Bracket: () => import("../../messages/en/Bracket.json"),
  Common: () => import("../../messages/en/Common.json"),
  DataExport: () => import("../../messages/en/DataExport.json"),
  Discord: () => import("../../messages/en/Discord.json"),
  Errors: () => import("../../messages/en/Errors.json"),
  Feedback: () => import("../../messages/en/Feedback.json"),
  Home: () => import("../../messages/en/Home.json"),
  Images: () => import("../../messages/en/Images.json"),
  Invite: () => import("../../messages/en/Invite.json"),
  Landing: () => import("../../messages/en/Landing.json"),
  Legal: () => import("../../messages/en/Legal.json"),
  Lifecycle: () => import("../../messages/en/Lifecycle.json"),
  LocaleSwitcher: () => import("../../messages/en/LocaleSwitcher.json"),
  Locales: () => import("../../messages/en/Locales.json"),
  Login: () => import("../../messages/en/Login.json"),
  Match: () => import("../../messages/en/Match.json"),
  Member: () => import("../../messages/en/Member.json"),
  Metadata: () => import("../../messages/en/Metadata.json"),
  Nav: () => import("../../messages/en/Nav.json"),
  NewTenant: () => import("../../messages/en/NewTenant.json"),
  NewTournament: () => import("../../messages/en/NewTournament.json"),
  NotFound: () => import("../../messages/en/NotFound.json"),
  Notifications: () => import("../../messages/en/Notifications.json"),
  Organizing: () => import("../../messages/en/Organizing.json"),
  Participants: () => import("../../messages/en/Participants.json"),
  Screenshots: () => import("../../messages/en/Screenshots.json"),
  RatingGuide: () => import("../../messages/en/RatingGuide.json"),
  Ratings: () => import("../../messages/en/Ratings.json"),
  Roles: () => import("../../messages/en/Roles.json"),
  Signup: () => import("../../messages/en/Signup.json"),
  Stages: () => import("../../messages/en/Stages.json"),
  Statistics: () => import("../../messages/en/Statistics.json"),
  Team: () => import("../../messages/en/Team.json"),
  Tenant: () => import("../../messages/en/Tenant.json"),
  ThemeSwitcher: () => import("../../messages/en/ThemeSwitcher.json"),
  Tickets: () => import("../../messages/en/Tickets.json"),
  Tournament: () => import("../../messages/en/Tournament.json"),
  TournamentForm: () => import("../../messages/en/TournamentForm.json"),
  TournamentSettings: () => import("../../messages/en/TournamentSettings.json"),
  TournamentStatus: () => import("../../messages/en/TournamentStatus.json"),
  Tournaments: () => import("../../messages/en/Tournaments.json"),
  VetoRoom: () => import("../../messages/en/VetoRoom.json"),
};

const loaders: Record<"pt" | "es" | "en", Loaders> = { pt, es, en };

/** Todos os namespaces de `locale`, no formato que o next-intl espera. */
export async function loadMessages(
  locale: "pt" | "es" | "en",
): Promise<Messages> {
  const entries = await Promise.all(
    Object.entries(loaders[locale]).map(
      async ([namespace, load]) => [namespace, (await load()).default] as const,
    ),
  );
  return Object.fromEntries(entries) as Messages;
}

/**
 * O que só Server Components leem (`getTranslations`, ou `useTranslations` num
 * componente sem "use client" que nenhum de cliente importa): um namespace ou
 * uma parte dele. Fica fora do que o layout manda ao navegador, de novo a cada
 * `router.refresh()`. Namespace novo vai ao cliente sem precisar de nada aqui.
 *
 * Componente de cliente que use algo desta lista mostra a chave no lugar do
 * texto (em dev, com o aviso no console): tire a linha daqui.
 */
export const SERVER_ONLY_MESSAGES = [
  "Admission",
  // O resto da home (as pendências de "Esperando você" e os avisos da
  // organização, `Organizing`) também aparece no sininho, no cliente.
  "Home.open",
  "Home.tenants",
  "Landing",
  // Os Termos de uso e a Política de privacidade: longos, e só o servidor
  // lê (as páginas, o rodapé e o PDF).
  "Legal",
  "Metadata",
  "NotFound",
  // O artigo do rating: longo e só de Server Components.
  "RatingGuide",
  // As regras por extenso (Regras e Visão geral): o maior bloco que o
  // cliente não lê.
  "Tournament.autoRules",
  "TournamentStatus",
] as const satisfies readonly NamespaceKeys<Messages, NestedKeyOf<Messages>>[];

type MessageTree = { [key: string]: MessageTree | string };

/** `tree` sem o caminho `[key, ...rest]`, sem mexer no original. */
function without(tree: MessageTree, [key, ...rest]: string[]): MessageTree {
  const { [key]: child, ...others } = tree;
  if (rest.length === 0) return others;
  return typeof child === "object"
    ? { ...others, [key]: without(child, rest) }
    : tree;
}

/**
 * As mensagens para o `IntlClientProvider` do layout: todas, menos
 * `SERVER_ONLY_MESSAGES`. Copia só o caminho de cada corte: os objetos de
 * `messages` são os dos módulos JSON, os mesmos em toda requisição.
 */
export function clientMessages(
  messages: Messages,
): NonNullable<IntlConfig["messages"]> {
  return SERVER_ONLY_MESSAGES.reduce<MessageTree>(
    (tree, path) => without(tree, path.split(".")),
    messages,
  ) as NonNullable<IntlConfig["messages"]>;
}
