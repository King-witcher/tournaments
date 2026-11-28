import type { components } from "@/shared/api/schema";
import { serverApi } from "@/shared/api/server";
import type { AuditQuery } from "./lib/audit-query";
import { type AuditSource, fetchAuditPage } from "./lib/fetch-page";

export type LoadedAudit =
  | { ok: true; data: components["schemas"]["AuditPage"] }
  | { ok: false; code: string; status?: number };

/**
 * A primeira página do registro do lugar, com os filtros do endereço. O
 * status vai junto: a administração responde 404 a quem não é superadmin, e
 * a comunidade, 403 ao jogador.
 */
export async function getAuditPage(
  source: AuditSource,
  query: AuditQuery,
): Promise<LoadedAudit> {
  const api = await serverApi();
  const res = await fetchAuditPage(api, source, query).catch(() => undefined);
  if (res?.data !== undefined) {
    return { ok: true, data: res.data };
  }
  return {
    ok: false,
    code: res?.error?.error ?? "internal",
    status: res?.response.status,
  };
}
