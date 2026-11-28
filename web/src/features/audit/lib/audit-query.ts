import { type AuditScope, isActionFilter } from "./actions";

/**
 * Os filtros do registro como ficam no endereço. O período vai em instantes
 * UTC (o começo do primeiro dia e o fim do último no fuso de quem filtrou):
 * a página é montada no servidor, que não sabe o fuso do navegador, e o
 * mesmo link mostra os mesmos eventos para quem o recebe.
 */
export type AuditQuery = {
  /** Quem agiu ou o alvo (id). */
  person?: number;
  /** Um código ou um domínio. */
  action?: string;
  /** Na comunidade: o slug do torneio. */
  tournament?: string;
  /** Na administração: o slug da comunidade. */
  tenant?: string;
  /** Na administração: os ids, também de comunidade e torneio que já saíram. */
  tenantId?: number;
  tournamentId?: number;
  /** Desde (ISO, inclusive). */
  from?: string;
  /** Antes de (ISO, exclusive). */
  to?: string;
};

type Search = Record<string, string | string[] | undefined>;

/** Um inteiro positivo do endereço, ou `undefined`. */
function positive(value: string | string[] | undefined) {
  if (typeof value !== "string" || !/^\d+$/.test(value)) return undefined;
  const n = Number(value);
  return Number.isSafeInteger(n) && n > 0 ? n : undefined;
}

function text(value: string | string[] | undefined) {
  return typeof value === "string" && value.trim() !== ""
    ? value.trim()
    : undefined;
}

/** Um instante ISO do endereço, normalizado; o que não é data fica de fora. */
function instant(value: string | string[] | undefined) {
  if (typeof value !== "string") return undefined;
  const time = Date.parse(value);
  return Number.isNaN(time) ? undefined : new Date(time).toISOString();
}

/** Os filtros lidos do endereço; o que não vale neste lugar fica de fora. */
export function parseAuditQuery(scope: AuditScope, search: Search): AuditQuery {
  const action = text(search.action);
  const query: AuditQuery = {
    action: action && isActionFilter(scope, action) ? action : undefined,
    from: instant(search.from),
    to: instant(search.to),
  };
  if (scope === "account") return query;
  query.person = positive(search.person);
  if (scope === "tenant") {
    query.tournament = text(search.tournament);
  } else if (scope === "admin") {
    query.tenant = text(search.tenant);
    query.tenantId = positive(search.tenant_id);
    query.tournamentId = positive(search.tournament_id);
  }
  return query;
}

/** O endereço da lista com os filtros (`base`: `/admin/audit`). */
export function auditHref(base: string, query: AuditQuery) {
  const params = new URLSearchParams();
  if (query.person !== undefined) params.set("person", String(query.person));
  if (query.action) params.set("action", query.action);
  if (query.tournament) params.set("tournament", query.tournament);
  if (query.tenant) params.set("tenant", query.tenant);
  if (query.tenantId !== undefined) {
    params.set("tenant_id", String(query.tenantId));
  }
  if (query.tournamentId !== undefined) {
    params.set("tournament_id", String(query.tournamentId));
  }
  if (query.from) params.set("from", query.from);
  if (query.to) params.set("to", query.to);
  const search = params.toString();
  return `${base}${search ? `?${search}` : ""}`;
}

/** Algum filtro está aplicado. */
export function isFiltered(query: AuditQuery) {
  return Object.values(query).some((value) => value !== undefined);
}
