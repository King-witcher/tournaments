import type { components } from "@/shared/api/schema";

type AuditPage = components["schemas"]["AuditPage"];
export type AuditTeam = components["schemas"]["AuditTeam"];

/**
 * Os nomes de agora das pessoas e dos times que os eventos citam pelo id
 * (`details` e `changes`), pelo id em texto, como a API devolve com cada
 * página.
 */
export type AuditNames = {
  people: Record<string, string>;
  teams: Record<string, AuditTeam>;
};

export const NO_NAMES: AuditNames = { people: {}, teams: {} };

export function namesOf(page: AuditPage): AuditNames {
  return { people: page.people ?? {}, teams: page.teams ?? {} };
}

/** Os nomes de duas páginas juntas ("Carregar mais"). */
export function mergeNames(a: AuditNames, b: AuditNames): AuditNames {
  return {
    people: { ...a.people, ...b.people },
    teams: { ...a.teams, ...b.teams },
  };
}
