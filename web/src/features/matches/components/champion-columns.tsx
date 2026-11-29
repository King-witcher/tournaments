"use client";

import { useTranslations } from "next-intl";
import type { ReactNode } from "react";

import { shownNickname } from "@/features/members/lib/nickname";
import type { components } from "@/shared/api/schema";
import { cn } from "@/shared/lib/cn";
import { type ChampionSlot, slotKey } from "../lib/played-champions";
import styles from "./champion-columns.module.scss";
import { ChampionSelect } from "./champion-select";

type Schemas = components["schemas"];

type Props = {
  slots: ChampionSlot[];
  /** Os campeões que cabem (os do torneio, banidos também). */
  options: Schemas["ChampionRef"][];
  names: { a: string; b: string };
  /** O slug escolhido de cada lugar (`slotKey`). */
  values: Record<string, string>;
  onChange: (key: string, slug: string) => void;
  /** O campo do mapa, na coluna do meio. */
  map: ReactNode;
};

/**
 * Os campos da correção nas colunas do alto do cartão da partida: o nome e o
 * campeão de cada lado na coluna dele (no TDM, um por jogador, com o apelido
 * no rótulo) e o mapa no meio; no celular, o mapa em cima e os lados lado a
 * lado, como o cartão.
 */
export function ChampionColumns({
  slots,
  options,
  names,
  values,
  onChange,
  map,
}: Props) {
  const t = useTranslations("Match.form");
  const tMember = useTranslations("Member");
  const side = (s: Schemas["Side"]) => (
    <div className={cn(styles.side, styles[s])}>
      <span className={styles.name}>{names[s]}</span>
      {slots
        .filter((slot) => slot.side === s)
        .map((slot) => {
          const key = slotKey(slot);
          return (
            <ChampionSelect
              key={key}
              label={
                slot.nickname == null
                  ? t("champion")
                  : shownNickname(slot.nickname, tMember("deletedAccount"))
              }
              options={options}
              value={values[key]}
              onChange={(slug) => onChange(key, slug)}
            />
          );
        })}
    </div>
  );
  return (
    <div className={styles.columns}>
      {side("a")}
      <div className={styles.map}>{map}</div>
      {side("b")}
    </div>
  );
}
