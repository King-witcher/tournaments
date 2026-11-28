import { useEffect, useState } from "react";

import { api } from "@/shared/api/client";
import type { Provider } from "../lib/providers";

/**
 * O provedor está instável: a API recebeu um 429 do Discord há pouco e não o
 * chama até a pausa acabar (`GET /auth/discord/status`, que lê só a memória
 * dela). Só o Discord tem o aviso. Pergunta uma vez, ao montar, e esquece
 * quando a pausa acaba; sem resposta, o botão fica como sempre, porque o
 * aviso é um extra e o Discord pode já ter voltado.
 */
export function useProviderUnstable(provider: Provider) {
  const [unstable, setUnstable] = useState(false);

  useEffect(() => {
    if (provider !== "discord") return;
    let active = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    api
      .GET("/auth/discord/status")
      .then(({ data }) => {
        if (!active || !data?.unstable) return;
        setUnstable(true);
        timer = setTimeout(
          () => setUnstable(false),
          data.retry_after_secs * 1000,
        );
      })
      .catch(() => {});
    return () => {
      active = false;
      clearTimeout(timer);
    };
  }, [provider]);

  return unstable;
}
