import { useEffect, useMemo, useState } from "react";

import {
  type PendingNotice,
  pendingNotices,
} from "@/features/organizing/lib/pending-notices";
import { useRealtimeHub } from "@/features/realtime/hooks/use-realtime-hub";
import { createRefreshScheduler } from "@/features/realtime/lib/refresh-scheduler";
import { api } from "@/shared/api/client";
import type { components } from "@/shared/api/schema";

type Schemas = components["schemas"];
type Lists = {
  mine?: Schemas["MyTournaments"];
  organizing?: Schemas["Organizing"];
};

/**
 * As pendências de quem vê, as mesmas de "Esperando você" na home, para o
 * sininho: ficam até a ação ser feita (vêm do estado, não das notificações).
 * Busca ao montar (o cabeçalho, a cada página carregada), ao reconectar (o que
 * mudou no meio se perdeu), a cada mudança de "Seus torneios" (`me`, que
 * também chega a quem organiza quando a lista dele muda) e a cada aviso; os
 * pedidos de perto viram uma busca só, e a aba escondida busca ao voltar
 * (`createRefreshScheduler`). `/me/organizing` vem com as listas vazias para
 * quem só joga. `undefined` até a primeira resposta; com a API fora, fica o
 * que já veio.
 */
export function usePendingNotices(
  focusAfter: string,
): PendingNotice[] | undefined {
  const hub = useRealtimeHub();
  const [lists, setLists] = useState<Lists>();

  useEffect(() => {
    let alive = true;
    const load = () => {
      Promise.all([
        api.GET("/me/tournaments").then(({ data }) => data),
        api.GET("/me/organizing").then(({ data }) => data),
      ])
        .then(([mine, organizing]) => {
          if (alive && mine && organizing) setLists({ mine, organizing });
        })
        .catch(() => {});
    };
    load();
    const scheduler = createRefreshScheduler(load);
    const offMessage = hub?.client.onMessage((message) => {
      if (
        (message.type === "changed" && message.scope === "me") ||
        message.type === "notify"
      )
        scheduler.request();
    });
    const offReconnect = hub?.client.onReconnect(() => scheduler.request());
    return () => {
      alive = false;
      scheduler.dispose();
      offMessage?.();
      offReconnect?.();
    };
  }, [hub]);

  return useMemo(
    () => lists && pendingNotices({ ...lists, focusAfter }),
    [lists, focusAfter],
  );
}
