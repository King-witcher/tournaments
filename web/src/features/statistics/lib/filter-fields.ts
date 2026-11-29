import type { getTranslations } from "next-intl/server";

import type { components } from "@/shared/api/schema";
import type { StatisticsQuery } from "./params";

/** Uma opção de um filtro: o valor do endereço e o rótulo. */
export type FilterOption = { value: string; label: string };

/**
 * Um filtro: `select` é uma lista curta que sempre tem valor (a modalidade)
 * ou "Todas" (a fase, com a opção de valor vazio); `search` é uma lista longa
 * em que se digita (jogador, time, mapa, campeão), e limpar o campo tira o
 * filtro.
 */
export type FilterField = {
  param: keyof StatisticsQuery;
  kind: "select" | "search";
  label: string;
  options: FilterOption[];
};

type Translate = Awaited<ReturnType<typeof getTranslations<"Statistics">>>;
type Label = components["schemas"]["StatisticsLabel"];

/** A modalidade (Duelo, TDM 2v2...), só com mais de uma. */
export function modalityField(sizes: number[], t: Translate): FilterField[] {
  if (sizes.length < 2) return [];
  return [
    {
      param: "team_size",
      kind: "select",
      label: t("filters.modality"),
      options: sizes.map((size) => ({
        value: String(size),
        label: size === 1 ? t("duel") : t("teams", { size }),
      })),
    },
  ];
}

/** O mapa e o campeão do escopo (o campeão só com draft no site). */
export function labelFields(
  options: { maps: Label[]; champions: Label[] },
  t: Translate,
): FilterField[] {
  const field = (param: "map" | "champion", items: Label[]): FilterField[] =>
    items.length === 0
      ? []
      : [
          {
            param,
            kind: "search",
            label: t(`filters.${param}`),
            options: items.map((item) => ({
              value: item.slug,
              label: item.name,
            })),
          },
        ];
  return [
    ...field("map", options.maps),
    ...field("champion", options.champions),
  ];
}
