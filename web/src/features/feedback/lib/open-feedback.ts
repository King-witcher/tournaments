/**
 * O evento que abre o formulário de feedback de fora do botão da barra: no
 * celular o botão some e "Enviar feedback" vira um item do painel da pessoa
 * (os dois são ilhas separadas do cabeçalho).
 */
export const OPEN_FEEDBACK = "telefrag:open-feedback";

export function openFeedback() {
  window.dispatchEvent(new Event(OPEN_FEEDBACK));
}
