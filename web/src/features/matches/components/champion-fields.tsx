"use client";

import { useTranslations } from "next-intl";

import { shownNickname } from "@/features/members/lib/nickname";
import type { components } from "@/shared/api/schema";
import { ComboBox } from "@/shared/ui/combo-box";
import { FormRow } from "@/shared/ui/form-row";
import { type ChampionSlot, slotKey } from "../lib/played-champions";

type Schemas = components["schemas"];

type Props = {
  slots: ChampionSlot[];
  /** Os campeões que cabem (os do torneio, banidos também). */
  options: Schemas["ChampionRef"][];
  names: { a: string; b: string };
  /** O slug escolhido de cada lugar (`slotKey`). */
  values: Record<string, string>;
  onChange: (key: string, slug: string) => void;
};

/**
 * O campeão que jogou cada lugar do draft, na correção da organização: um
 * campo por lado (duelo) ou por jogador (times), começando no que vale hoje.
 * Lista longa, então `ComboBox`; sem esvaziar (o lugar sempre teve campeão).
 */
export function ChampionFields({
  slots,
  options,
  names,
  values,
  onChange,
}: Props) {
  const t = useTranslations("Match.form");
  const tMember = useTranslations("Member");
  return (
    <FormRow columns={2}>
      {slots.map((s) => {
        const key = slotKey(s);
        const who =
          s.nickname == null
            ? names[s.side]
            : shownNickname(s.nickname, tMember("deletedAccount"));
        return (
          <ComboBox<Schemas["ChampionRef"]>
            key={key}
            titleText={t("champion", { name: who })}
            items={options}
            itemToString={(c) => c?.name ?? ""}
            selectedItem={options.find((c) => c.slug === values[key]) ?? null}
            onChange={({ selectedItem }) => {
              if (selectedItem) onChange(key, selectedItem.slug);
            }}
          />
        );
      })}
    </FormRow>
  );
}
