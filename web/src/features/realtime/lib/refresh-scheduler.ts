/** O primeiro aviso espera só o bastante para juntar os da mesma mudança. */
const FIRST_DELAY_MS = 300;
/**
 * O mesmo, ao vivo: os avisos de uma mudança chegam juntos (saem do mesmo
 * lote do despachante), e cada ms aqui atrasa a tela do adversário.
 */
const LIVE_FIRST_DELAY_MS = 50;
/**
 * Fora do ao vivo, o primeiro aviso espera mais um sorteio até isto: cada
 * série decidida (e cada passo de veto) avisa todas as abas do torneio, e sem
 * o sorteio elas recarregariam juntas, no mesmo instante, contra uma API de
 * pouca CPU e poucas conexões.
 */
const SPREAD_MS = 1500;
/** Depois de uma recarga, os avisos desta janela viram uma recarga só. */
const WINDOW_MS = 1500;
/**
 * A janela de quem acompanha algo ao vivo (o veto: cada passo tem 30 s, e
 * esperar 1,5 s pelo passo do adversário pesa).
 */
const LIVE_WINDOW_MS = 500;

const hidden = () => document.visibilityState === "hidden";

/**
 * Junta os pedidos de recarga: o primeiro sai entre 0,3 e 1,8 s (50 ms com `live`)
 * e os que chegam até 1,5 s depois da última recarga (0,5 s com `live`)
 * viram uma só. Com a aba escondida não recarrega (cada recarga lê a sessão
 * na API, e a cota do Redis é contada): guarda que ficou desatualizada e
 * recarrega uma vez ao voltar a ser vista.
 */
export function createRefreshScheduler(refresh: () => void) {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let last = Number.NEGATIVE_INFINITY;
  let stale = false;

  const fire = () => {
    timer = undefined;
    if (hidden()) {
      stale = true;
      return;
    }
    last = Date.now();
    refresh();
  };

  const request = (live = false) => {
    if (hidden()) {
      stale = true;
      return;
    }
    if (timer !== undefined) return;
    const first = live
      ? LIVE_FIRST_DELAY_MS
      : FIRST_DELAY_MS + Math.random() * SPREAD_MS;
    const window = live ? LIVE_WINDOW_MS : WINDOW_MS;
    const wait = Math.max(first, last + window - Date.now());
    timer = setTimeout(fire, wait);
  };

  const onVisibility = () => {
    if (hidden() || !stale) return;
    stale = false;
    request();
  };
  document.addEventListener("visibilitychange", onVisibility);

  return {
    request,
    dispose() {
      clearTimeout(timer);
      document.removeEventListener("visibilitychange", onVisibility);
    },
  };
}
