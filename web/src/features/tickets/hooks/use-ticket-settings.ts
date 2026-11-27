"use client";

import { useEffect, useState } from "react";

import { api } from "@/shared/api/client";
import type { components } from "@/shared/api/schema";

type Settings = components["schemas"]["TicketSettings"];

/**
 * Se os chamados aceitam imagens e os limites delas (`GET /tickets/settings`,
 * pública e sem sessão), buscado ao montar o formulário que as usa, e não com
 * a página: o Modal de abrir chamado quase nunca abre. `undefined` até chegar
 * e `null` se a API falhar (o formulário segue sem imagens).
 */
export function useTicketSettings() {
  const [settings, setSettings] = useState<Settings | null>();
  useEffect(() => {
    let alive = true;
    api
      .GET("/tickets/settings")
      .then(({ data }) => alive && setSettings(data ?? null))
      .catch(() => alive && setSettings(null));
    return () => {
      alive = false;
    };
  }, []);
  return settings;
}
