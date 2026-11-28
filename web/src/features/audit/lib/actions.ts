import type { components } from "@/shared/api/schema";

/** Um código do registro (`tournament.settings_changed`). */
export type AuditAction = components["schemas"]["Action"];

/** O domínio de um código (`tournament`), o primeiro nível do filtro. */
export type AuditDomain = AuditAction extends `${infer D}.${string}`
  ? D
  : never;

/** O que vem depois do domínio (`settings_changed`). */
type ActionOf<D extends AuditDomain> =
  Extract<AuditAction, `${D}.${string}`> extends `${D}.${infer A}` ? A : never;

/**
 * O catálogo inteiro, por domínio, na ordem do filtro. A conferência no fim
 * do arquivo acusa um código do schema que ficou de fora.
 */
export const ACTIONS = {
  account: [
    "signed_in",
    "sign_in_failed",
    "session_revoked",
    "created",
    "password_set",
    "password_changed",
    "password_removed",
    "email_changed",
    "identity_linked",
    "identity_unlinked",
    "profile_changed",
    "data_exported",
    "deletion_scheduled",
    "deletion_cancelled",
    "deleted",
  ],
  tenant: [
    "created",
    "settings_changed",
    "ownership_transferred",
    "deletion_scheduled",
    "deletion_cancelled",
    "deleted",
  ],
  member: ["joined", "left", "removed", "role_changed", "nickname_changed"],
  invite: ["rotated"],
  discord: ["webhook_changed"],
  rating: ["settings_changed", "adjusted"],
  tournament: [
    "created",
    "settings_changed",
    "translation_changed",
    "published",
    "unpublished",
    "check_in_opened",
    "check_in_closed",
    "started",
    "start_undone",
    "deleted",
  ],
  stage: ["check_in_opened", "started", "start_undone", "tie_decided"],
  team: [
    "drawn",
    "formation_changed",
    "roster_changed",
    "substituted",
    "player_removed",
    "player_left",
    "merged",
    "shorthanded_kept",
    "seeding_changed",
    "withdrew",
  ],
  participant: [
    "registered",
    "unregistered",
    "added",
    "removed",
    "checked_in",
    "check_in_undone",
    "withdrew",
    "reserve_joined",
    "reserve_added",
    "reserve_left",
  ],
  match: [
    "game_entered",
    "game_corrected",
    "game_replayed",
    "result_set",
    "veto_undone",
    "screenshot_removed",
  ],
  admin: ["impersonation_started", "impersonation_ended"],
  feedback: ["deleted"],
  scanner: ["unbanned"],
} as const satisfies { [D in AuditDomain]: readonly ActionOf<D>[] };

type Listed = {
  [D in keyof typeof ACTIONS]: `${D}.${(typeof ACTIONS)[D][number]}`;
}[keyof typeof ACTIONS];

// Um código novo no schema sem lugar acima não compila.
const complete: [Exclude<AuditAction, Listed>] extends [never] ? true : false =
  true;
void complete;

/**
 * Onde o registro é lido: a conta, a comunidade, um torneio dela ou a
 * administração.
 */
export type AuditScope = "account" | "tenant" | "tournament" | "admin";

/** Os domínios que cada lugar mostra no filtro (os que a API devolve lá). */
export const SCOPE_DOMAINS: Record<AuditScope, readonly AuditDomain[]> = {
  account: ["account"],
  tenant: [
    "tenant",
    "member",
    "invite",
    "discord",
    "rating",
    "tournament",
    "stage",
    "team",
    "participant",
    "match",
  ],
  // O link de inscrição do torneio é `invite.rotated` com o escopo dele.
  tournament: ["tournament", "stage", "team", "participant", "match", "invite"],
  admin: Object.keys(ACTIONS) as AuditDomain[],
};

/** Os códigos de um domínio, inteiros (`member.joined`). */
export function domainActions(domain: AuditDomain): AuditAction[] {
  return ACTIONS[domain].map((name) => `${domain}.${name}` as AuditAction);
}

/** O domínio de um código. */
export function domainOf(action: AuditAction): AuditDomain {
  return action.split(".")[0] as AuditDomain;
}

/** O filtro de ação vale neste lugar: um domínio dele ou um código de um deles. */
export function isActionFilter(scope: AuditScope, value: string) {
  const [domain, name] = value.split(".");
  const domains = SCOPE_DOMAINS[scope] as readonly string[];
  if (!domains.includes(domain)) return false;
  if (name === undefined) return true;
  return (ACTIONS[domain as AuditDomain] as readonly string[]).includes(name);
}
