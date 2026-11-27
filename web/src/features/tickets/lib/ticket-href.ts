/** A lista de chamados do torneio (`base` é o endereço do torneio). */
export function ticketsHref(base: string) {
  return `${base}/tickets`;
}

/** O chamado `number` do torneio. */
export function ticketHref(base: string, number: number) {
  return `${ticketsHref(base)}/${number}`;
}
