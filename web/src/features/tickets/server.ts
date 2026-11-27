import { cache } from "react";

import type { components } from "@/shared/api/schema";
import { serverApi } from "@/shared/api/server";

type Schemas = components["schemas"];

/**
 * Os chamados do torneio que quem vê alcança (a organização, todos; os
 * outros, os que abriram), um pedido por página. `null` se a API falhou. Lê
 * a sessão: quem usa fica em `<Suspense>`.
 */
export const getTickets = cache(
  async (
    tenant: string,
    slug: string,
  ): Promise<Schemas["TicketList"] | null> => {
    const api = await serverApi();
    const res = await api
      .GET("/tenants/{slug}/tournaments/{tournament}/tickets", {
        params: { path: { slug: tenant, tournament: slug } },
      })
      .catch(() => undefined);
    return res?.data ?? null;
  },
);

export type LoadedTicket =
  | { kind: "ok"; ticket: Schemas["Ticket"] }
  | { kind: "error"; code: string };

/**
 * O chamado `number`, com a conversa; o código do erro (o de outra pessoa é
 * `ticket.not_found`). Um número que não é número de chamado (`abc`, `0`) também
 * é `ticket.not_found`, sem perguntar à API (que responderia 400).
 */
export const getTicket = cache(
  async (
    tenant: string,
    slug: string,
    number: number,
  ): Promise<LoadedTicket> => {
    const api = await serverApi();
    const res = await api
      .GET("/tenants/{slug}/tournaments/{tournament}/tickets/{ticket}", {
        params: { path: { slug: tenant, tournament: slug, ticket: number } },
      })
      .catch(() => undefined);
    if (res?.data) return { kind: "ok", ticket: res.data };
    return { kind: "error", code: res?.error?.error ?? "internal" };
  },
);

/**
 * Se os chamados aceitam imagens nesta API e os limites (`GET /tickets/settings`,
 * pública e sem sessão); `null` se a API falhou (o campo some).
 */
export const getTicketSettings = cache(
  async (): Promise<Schemas["TicketSettings"] | null> => {
    const api = await serverApi();
    const res = await api.GET("/tickets/settings").catch(() => undefined);
    return res?.data ?? null;
  },
);
