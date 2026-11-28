import type { operations } from "@/shared/api/schema";

export type FeedbackFilter = NonNullable<
  NonNullable<operations["list_feedback"]["parameters"]["query"]>["status"]
>;

export const FEEDBACK_FILTERS: FeedbackFilter[] = [
  "open",
  "new",
  "seen",
  "resolved",
  "archived",
  "all",
];

/** A lista de feedback como fica no endereço. */
export type FeedbackQuery = { status?: FeedbackFilter; page?: number };

/** As listas com busca (comunidades, contas) como ficam no endereço. */
export type ListQuery = { q?: string; page?: number };

type Search = Record<string, string | string[] | undefined>;

/** Um inteiro positivo do endereço, ou `undefined`. */
function positive(value: string | string[] | undefined) {
  if (typeof value !== "string" || !/^\d+$/.test(value)) return undefined;
  const n = Number(value);
  return Number.isSafeInteger(n) && n > 0 ? n : undefined;
}

export function parseFeedbackQuery(search: Search): FeedbackQuery {
  const status = FEEDBACK_FILTERS.find((f) => f === search.status);
  return { status, page: positive(search.page) };
}

export function parseListQuery(search: Search): ListQuery {
  const q = typeof search.q === "string" ? search.q.trim() : "";
  return { q: q || undefined, page: positive(search.page) };
}

/** O endereço da lista com o filtro (o padrão e a página 1 ficam de fora). */
export function feedbackHref(query: FeedbackQuery) {
  const params = new URLSearchParams();
  if (query.status && query.status !== "open") {
    params.set("status", query.status);
  }
  if (query.page && query.page > 1) params.set("page", String(query.page));
  const search = params.toString();
  return `/admin/feedback${search ? `?${search}` : ""}`;
}

/** O endereço de uma lista com busca (`base`: `/admin/tenants`). */
export function listHref(base: string, query: ListQuery) {
  const params = new URLSearchParams();
  if (query.q) params.set("q", query.q);
  if (query.page && query.page > 1) params.set("page", String(query.page));
  const search = params.toString();
  return `${base}${search ? `?${search}` : ""}`;
}
