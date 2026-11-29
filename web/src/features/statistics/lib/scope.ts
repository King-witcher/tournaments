/**
 * O que a página mostra além dos números: onde os destaques levam e o que os
 * filtros aplicados mudam nas seções.
 */
export type StatisticsScope = {
  /** A comunidade, para os links dos destaques. */
  tenant: string;
  /** Os destaques dizem o torneio (comunidade e pessoa; no torneio, não). */
  showTournament: boolean;
  /**
   * Há um jogador ou time em perspectiva (o filtro, ou a página da pessoa):
   * as seções mostram o que ele escolhe e bane e o que banem contra ele, e os
   * líderes somem.
   */
  focus: boolean;
  /** O mapa filtrado (slug): a seção Mapas vira os anéis dele. */
  map?: string;
  /** O campeão filtrado (slug): a seção Campeões vira os anéis dele. */
  champion?: string;
};
