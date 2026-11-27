"use client";

import { useEffect, useState } from "react";

import { api } from "@/shared/api/client";
import type { components } from "@/shared/api/schema";

type Settings = components["schemas"]["FeedbackSettings"];

/** Lido uma vez por carga do site: não muda enquanto a API não reinicia. */
let saved: Promise<Settings | null> | undefined;

function load() {
  saved ??= api
    .GET("/feedback/settings")
    .then((res) => res.data ?? null)
    .catch(() => null)
    .then((value) => {
      // A falha não fica guardada: a próxima abertura pergunta de novo.
      if (!value) saved = undefined;
      return value;
    });
  return saved;
}

/**
 * Se dá para anexar imagens e os limites (`GET /feedback/settings`), pedido
 * na primeira abertura do formulário e não a cada página: o botão está em
 * todas. `undefined` enquanto chega; `null` se a API falhou (só o texto).
 */
export function useFeedbackSettings() {
  const [settings, setSettings] = useState<Settings | null | undefined>();
  useEffect(() => {
    let alive = true;
    load().then((value) => {
      if (alive) setSettings(value);
    });
    return () => {
      alive = false;
    };
  }, []);
  return settings;
}
