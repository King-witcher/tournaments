import { useSyncExternalStore } from "react";

import { audioRunning, subscribeAudio } from "@/shared/lib/audio";

/**
 * Se o som da página toca (`shared/lib/audio`): falso ao abrir ou recarregar a
 * página, até o primeiro clique ou tecla. No servidor e até hidratar,
 * verdadeiro (nada a avisar antes de saber).
 */
export function useAudioRunning() {
  return useSyncExternalStore(subscribeAudio, audioRunning, () => true);
}
