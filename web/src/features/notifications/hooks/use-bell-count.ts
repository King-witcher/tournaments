import { useEffect, useState } from "react";

import type { PendingNotice } from "@/features/organizing/lib/pending-notices";
import { useUnreadCount } from "@/features/realtime/hooks/use-unread-count";
import { api } from "@/shared/api/client";

/** O maior `limit` de `GET /me/notifications`. */
const MAX_LIMIT = 100;
/** Os avisos de um lote do despachante chegam juntos: uma busca só. */
const DELAY_MS = 300;

/** O endereço sem a busca (`?ties=open`): o que a pendência e o aviso têm em comum. */
const page = (path: string) => path.split("?")[0];

/**
 * O número do sininho: o que espera quem vê, as pendências (que só saem com a
 * ação feita) e as notificações não lidas, contando uma vez o aviso cuja
 * página é a de uma pendência ("P4 enviou a partida 2" e "Confirme a partida
 * 2" são a mesma coisa). Sem pendência, é a contagem do socket, sem busca;
 * com, busca os endereços das não lidas a cada mudança da contagem. Até a
 * busca chegar, soma as duas.
 */
export function useBellCount(pending: PendingNotice[] | undefined) {
  const unread = useUnreadCount() ?? 0;
  const pages = new Set(pending?.map((notice) => page(notice.path)));
  const [unreadPages, setUnreadPages] = useState<string[]>();
  const needed = pages.size > 0 && unread > 0;

  // biome-ignore lint/correctness/useExhaustiveDependencies: busca de novo a cada mudança da contagem.
  useEffect(() => {
    if (!needed) return;
    let alive = true;
    const timer = setTimeout(() => {
      api
        .GET("/me/notifications", {
          params: { query: { read: false, limit: MAX_LIMIT } },
        })
        .then(({ data }) => {
          if (alive && data)
            setUnreadPages(
              data.notifications.map(({ notice }) => page(notice.path)),
            );
        })
        .catch(() => {});
    }, DELAY_MS);
    return () => {
      alive = false;
      clearTimeout(timer);
    };
  }, [needed, unread]);

  const tasks = pending?.length ?? 0;
  if (!needed || !unreadPages) return tasks + unread;
  const covered = unreadPages.filter((path) => pages.has(path)).length;
  return tasks + Math.max(0, unread - covered);
}
