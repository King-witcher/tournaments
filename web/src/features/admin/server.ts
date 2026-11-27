import { notFound } from "next/navigation";

import type { components } from "@/shared/api/schema";
import { serverApi } from "@/shared/api/server";
import type { FeedbackQuery, ListQuery } from "./lib/admin-query";

type Loaded<T> = { ok: true; data: T } | { ok: false; code: string };

/**
 * A resposta de uma rota `/admin`: 404 (quem não é superadmin, ou o
 * feedback que não existe mais) vira a página "não encontrada"; outro erro,
 * o código, para a página dizer.
 */
async function load<T>(
  request: Promise<{
    data?: T;
    error?: { error: string };
    response: Response;
  }>,
): Promise<Loaded<T>> {
  const res = await request.catch(() => undefined);
  if (res?.response.status === 404) notFound();
  if (res?.data !== undefined) return { ok: true, data: res.data };
  return { ok: false, code: res?.error?.error ?? "internal" };
}

export async function getFeedbackPage(query: FeedbackQuery) {
  const api = await serverApi();
  return load<components["schemas"]["FeedbackPage"]>(
    api.GET("/admin/feedback", {
      params: { query: { status: query.status, page: query.page } },
    }),
  );
}

/** O feedback inteiro; abrir marca como visto (na API). */
export async function getFeedback(id: number) {
  const api = await serverApi();
  return load<components["schemas"]["FeedbackDetail"]>(
    api.GET("/admin/feedback/{id}", { params: { path: { id } } }),
  );
}

export async function getAdminTenants(query: ListQuery) {
  const api = await serverApi();
  return load<components["schemas"]["AdminTenantPage"]>(
    api.GET("/admin/tenants", {
      params: { query: { q: query.q, page: query.page } },
    }),
  );
}

export async function getAdminAccounts(query: ListQuery) {
  const api = await serverApi();
  return load<components["schemas"]["AdminAccountPage"]>(
    api.GET("/admin/accounts", {
      params: { query: { q: query.q, page: query.page } },
    }),
  );
}

export async function getScannerBans(page?: number) {
  const api = await serverApi();
  return load<components["schemas"]["ScannerBanPage"]>(
    api.GET("/admin/scanners", { params: { query: { page } } }),
  );
}
