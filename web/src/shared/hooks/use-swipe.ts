import { type PointerEvent, type SyntheticEvent, useRef } from "react";

/** Quanto o dedo anda na horizontal para contar como deslizar (px). */
const MIN_DISTANCE = 48;

/**
 * Deslizar para o lado no toque: para a esquerda chama `onNext`, para a
 * direita `onPrevious`. Espalhe o retorno no elemento e dê a ele
 * `touch-action: pan-y` (a rolagem da página continua; o deslize horizontal
 * chega aqui). O clique que o navegador dispara no fim do deslize é engolido,
 * para a imagem que é botão não abrir ao passar. Mouse e caneta não deslizam:
 * têm os botões.
 *
 * @example
 * <button type="button" className={styles.image} {...useSwipe(prev, next)} />
 */
export function useSwipe(onPrevious: () => void, onNext: () => void) {
  const start = useRef<{ x: number; y: number } | null>(null);
  const swiped = useRef(false);

  return {
    onPointerDown(event: PointerEvent) {
      swiped.current = false;
      start.current =
        event.pointerType === "touch"
          ? { x: event.clientX, y: event.clientY }
          : null;
    },
    onPointerUp(event: PointerEvent) {
      const from = start.current;
      start.current = null;
      if (!from) return;
      const dx = event.clientX - from.x;
      const dy = event.clientY - from.y;
      if (Math.abs(dx) < MIN_DISTANCE || Math.abs(dx) < Math.abs(dy)) return;
      swiped.current = true;
      if (dx < 0) onNext();
      else onPrevious();
    },
    onPointerCancel() {
      start.current = null;
    },
    onClickCapture(event: SyntheticEvent) {
      if (!swiped.current) return;
      swiped.current = false;
      event.preventDefault();
      event.stopPropagation();
    },
  };
}
