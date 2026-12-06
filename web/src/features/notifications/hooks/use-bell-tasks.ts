import { useEffect, useMemo, useState } from "react";

import {
  type PendingNotice,
  pendingNotices,
} from "@/features/organizing/lib/pending-notices";
import { useRealtimeHub } from "@/features/realtime/hooks/use-realtime-hub";
import { createRefreshScheduler } from "@/features/realtime/lib/refresh-scheduler";
import { ongoingMatch } from "@/features/tournaments/lib/my-tournaments";
import { usePathname } from "@/i18n/navigation";
import { api } from "@/shared/api/client";
import type { components } from "@/shared/api/schema";

type Schemas = components["schemas"];
type Lists = {
  mine?: Schemas["MyTournaments"];
  organizing?: Schemas["Organizing"];
};

/** Uma série aberta de quem vê que espera outro: `path` é a página dela, sem o idioma. */
export type OngoingSeries = {
  path: string;
  entry: Schemas["MyTournament"];
  next: Schemas["NextMatch"];
};

export type BellTasks = {
  /** O que espera quem vê, as mesmas pendências de "Esperando você" na home. */
  pending: PendingNotice[];
  /** As séries abertas dele que esperam outro: não pedem nada, não contam no número. */
  ongoing: OngoingSeries[];
};

/** A página de uma série (`/comunidade/torneio/matches/chave`). */
const SERIES_PATH = /^\/[^/]+\/[^/]+\/matches\/[^/]+$/;

/**
 * As pendências de quem vê (ficam até a ação ser feita: vêm do estado, não
 * das notificações) e as séries dele em andamento, para o sininho. Na página
 * de uma série, nada daquela série: a pessoa já está nela (fora dela, volta).
 * Busca ao montar (o cabeçalho, a cada página carregada), ao reconectar (o
 * que mudou no meio se perdeu), a cada mudança de "Seus torneios" (`me`, que
 * também chega a quem organiza quando a lista dele muda) e a cada aviso; os
 * pedidos de perto viram uma busca só, e a aba escondida busca ao voltar
 * (`createRefreshScheduler`). `/me/organizing` vem com as listas vazias para
 * quem só joga. `undefined` até a primeira resposta; com a API fora, fica o
 * que já veio.
 */
export function useBellTasks(focusAfter: string): BellTasks | undefined {
  const hub = useRealtimeHub();
  const pathname = usePathname();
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

  return useMemo(() => {
    if (!lists) return undefined;
    const elsewhere = (path: string) =>
      path !== pathname || !SERIES_PATH.test(path);
    const ongoing = (lists.mine?.registered ?? []).flatMap((entry) => {
      const next = ongoingMatch(entry);
      if (!next) return [];
      const path = `/${entry.tenant_slug}/${entry.tournament.slug}/matches/${next.key}`;
      return elsewhere(path) ? [{ path, entry, next }] : [];
    });
    return {
      pending: pendingNotices({ ...lists, focusAfter }).filter((notice) =>
        elsewhere(notice.path),
      ),
      ongoing,
    };
  }, [lists, focusAfter, pathname]);
}
