"use client";

import { useTranslations } from "next-intl";
import { useOptimistic } from "react";

import { useSearchTransition } from "@/features/members/hooks/use-search-transition";
import { Dropdown } from "@/shared/ui/dropdown";
import { statisticsHref } from "../lib/params";

type Props = {
  /** A página, sem filtro. */
  base: string;
  /** As modalidades com dado (jogadores por time). */
  sizes: number[];
  value: number;
};

/**
 * A modalidade (Duelo, TDM 2v2...) em cima das estatísticas, um `Dropdown`
 * inline que filtra a página: os pools mudam de uma para outra, então nunca
 * se misturam. Trocar muda o endereço (`?team_size=`) e marca na hora; o
 * conteúdo fica em esqueleto até chegar (`SearchTransition`).
 */
export function TeamSizeSelect({ base, sizes, value }: Props) {
  const t = useTranslations("Statistics");
  const { navigate } = useSearchTransition();
  const [shown, setShown] = useOptimistic(value);
  const label = (size: number) =>
    size === 1 ? t("duel") : t("teams", { size });
  return (
    <Dropdown<number>
      type="inline"
      titleText={t("modality")}
      label={label(shown)}
      items={sizes}
      itemToString={(size) => (size == null ? "" : label(size))}
      selectedItem={shown}
      onChange={({ selectedItem }) => {
        if (selectedItem == null || selectedItem === shown) return;
        navigate(statisticsHref(base, { team_size: selectedItem }), () =>
          setShown(selectedItem),
        );
      }}
    />
  );
}
