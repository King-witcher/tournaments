"use client";

import { ChampionPortrait } from "@/features/champions/components/champion-portrait";
import type { components } from "@/shared/api/schema";
import { Dropdown } from "@/shared/ui/dropdown";
import styles from "./map-select.module.scss";

type ChampionRef = components["schemas"]["ChampionRef"];

type Props = {
  label: string;
  options: ChampionRef[];
  value: string;
  onChange: (slug: string) => void;
};

/**
 * O campeão que jogou um lugar do draft, numa lista com o retrato de cada um
 * ao lado do nome (também no escolhido), como a dos mapas (`MapSelect`). Sem
 * esvaziar: o lugar sempre teve campeão.
 */
export function ChampionSelect({ label, options, value, onChange }: Props) {
  const option = (c: ChampionRef | null) =>
    c ? (
      <span className={styles.option}>
        <span className={styles.portrait}>
          <ChampionPortrait slug={c.slug} shape="big" />
        </span>
        {c.name}
      </span>
    ) : (
      ""
    );
  return (
    <Dropdown<ChampionRef | null>
      titleText={label}
      label=""
      items={options}
      itemToString={(c) => c?.name ?? ""}
      itemToElement={option}
      renderSelectedItem={option}
      selectedItem={options.find((c) => c.slug === value) ?? null}
      onChange={({ selectedItem }) => {
        if (selectedItem) onChange(selectedItem.slug);
      }}
    />
  );
}
