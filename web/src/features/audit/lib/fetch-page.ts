import type { Client } from "openapi-fetch";

import type { ApiResponse } from "@/shared/api/call";
import type { components, paths } from "@/shared/api/schema";
import type { AuditQuery } from "./audit-query";

/** Onde a página é lida: o lugar e, na comunidade, o slug dela. */
export type AuditSource =
  | { scope: "account" }
  | { scope: "tenant"; tenant: string }
  | { scope: "tournament"; tenant: string; tournament: string }
  | { scope: "admin" };

/** A comunidade do lugar (a dele ou a do torneio); na conta e na administração, nenhuma. */
export function sourceTenant(source: AuditSource) {
  return source.scope === "tenant" || source.scope === "tournament"
    ? source.tenant
    : undefined;
}

/**
 * Uma página do registro, pela rota do lugar (a mesma no servidor, com o
 * `serverApi`, e no navegador, com o `api`, no "Carregar mais").
 */
export function fetchAuditPage(
  client: Client<paths>,
  source: AuditSource,
  query: AuditQuery,
  cursor?: string,
): Promise<ApiResponse<components["schemas"]["AuditPage"]>> {
  const common = {
    action: query.action,
    from: query.from,
    to: query.to,
    cursor,
  };
  switch (source.scope) {
    case "account":
      return client.GET("/me/activity", { params: { query: common } });
    case "tenant":
      return client.GET("/tenants/{slug}/audit", {
        params: {
          path: { slug: source.tenant },
          query: {
            ...common,
            person: query.person,
            tournament: query.tournament,
          },
        },
      });
    case "tournament":
      return client.GET("/tenants/{slug}/tournaments/{tournament}/audit", {
        params: {
          path: { slug: source.tenant, tournament: source.tournament },
          query: { ...common, person: query.person },
        },
      });
    case "admin":
      return client.GET("/admin/audit", {
        params: {
          query: {
            ...common,
            person: query.person,
            tenant: query.tenant,
            tenant_id: query.tenantId,
            tournament_id: query.tournamentId,
          },
        },
      });
  }
}
