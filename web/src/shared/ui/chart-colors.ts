/**
 * Uma cor com significado, no lugar da paleta categórica: `positive` (teal:
 * vitória, escolhido), `positive-secondary` (outro passo do teal: o decisivo,
 * jogado sem escolha), `negative` (roxo: derrota, banido) e `neutral` (cinza:
 * o que ficou de fora). Leem sem legenda e seguem o tema (`_chart-tones.scss`).
 */
export type ChartTone =
  | "positive"
  | "positive-secondary"
  | "negative"
  | "neutral";

/** A cor de cada série que tem significado, pelo nome da série (`group`). */
export type ChartTones = Partial<Record<string, ChartTone>>;

const ESCAPES: Record<string, string> = {
  "&": "&amp;",
  "<": "&lt;",
  ">": "&gt;",
  '"': "&quot;",
  "'": "&#39;",
};

/** Texto para dentro do HTML do tooltip (o nome de quem jogou é de usuário). */
export function escapeHtml(text: string) {
  return text.replace(/[&<>"']/g, (c) => ESCAPES[c]);
}

/**
 * A escala de cores do Carbon Charts (`color.scale`) para as séries com
 * `tone`; as outras seguem a paleta do pacote, em ordem, com o hover dela.
 */
export function toneScale(tones: ChartTones | undefined) {
  return Object.fromEntries(
    Object.entries(tones ?? {}).map(([group, tone]) => [
      group,
      `var(--chart-tone-${tone})`,
    ]),
  );
}

/**
 * O quadradinho da cor de uma série no tooltip: a do `tone`, ou a classe da
 * paleta do Carbon Charts, que dá a cor pela posição da série entre `groups`
 * (até 5 séries, a paleta daquele número; acima, a de 14), como o pacote faz.
 */
export function swatchHtml(
  group: string,
  groups: readonly string[],
  tones: ChartTones | undefined,
) {
  const tone = tones?.[group];
  if (tone) {
    return `<div class="tooltip-color" style="background-color: var(--chart-tone-${tone})"></div>`;
  }
  const size = groups.length > 5 ? 14 : groups.length;
  const index = (Math.max(0, groups.indexOf(group)) % 14) + 1;
  return `<div class="tooltip-color tooltip-${size}-1-${index}"></div>`;
}

/** Uma linha do tooltip: o rótulo, o valor e, com `swatch`, a cor da série. */
export type TooltipRow = {
  label: string;
  value?: string;
  swatch?: string;
  bold?: boolean;
};

/**
 * O HTML do tooltip (`tooltip.customHTML`) na marcação do próprio Carbon
 * Charts, para o tooltip dizer o que a página quer ("Awoken", "Taxa de ban:
 * 60% · 3 de 5") em vez de "y-value" e "Grupo".
 */
export function tooltipHtml(rows: TooltipRow[]) {
  const items = rows.map(
    (row) =>
      `<li><div class="datapoint-tooltip${row.bold ? " bold" : ""}">${row.swatch ?? ""}<div class="label"><p>${escapeHtml(row.label)}</p></div>${row.value === undefined ? "" : `<p class="value">${escapeHtml(row.value)}</p>`}</div></li>`,
  );
  return `<ul class="multi-tooltip">${items.join("")}</ul>`;
}
