"use client";

import { useTranslations } from "next-intl";
import { useMemo, useOptimistic } from "react";

import { useSearchTransition } from "@/features/members/hooks/use-search-transition";
import { teamName } from "@/features/teams/lib/team-name";
import type { components } from "@/shared/api/schema";
import { ComboBox } from "@/shared/ui/combo-box";
import { statisticsHref } from "../lib/params";

type Props = {
  /** A página, sem filtro. */
  base: string;
  /** A fase mostrada, que a troca mantém. */
  stage: number | undefined;
  teams: components["schemas"]["Team"][];
  /** O time escolhido. */
  value: number | undefined;
  /** No duelo, o time é o jogador. */
  duel: boolean;
};

type Item = { id: number; label: string };

/**
 * O time (ou, no duelo, o jogador) cujos mapas e campeões aparecem embaixo:
 * digita e filtra. Escolher muda o endereço (`?team=`), mantendo a fase;
 * limpar tira o detalhe. O detalhe fica em esqueleto até chegar.
 */
export function TeamSelect({ base, stage, teams, value, duel }: Props) {
  const t = useTranslations("Statistics.focus");
  const tTeam = useTranslations("Team");
  const tMember = useTranslations("Member");
  const { navigate } = useSearchTransition();
  const [shown, setShown] = useOptimistic(value);
  // Os mesmos objetos a cada render: o Carbon compara o item escolhido.
  const items = useMemo<Item[]>(
    () =>
      teams.map((team) => ({
        id: team.id,
        label: teamName(team, {
          deleted: tMember("deletedAccount"),
          teamOf: (captain) => tTeam("teamOf", { captain }),
        }),
      })),
    [teams, tTeam, tMember],
  );
  return (
    <ComboBox<Item>
      titleText={duel ? t("choosePlayer") : t("chooseTeam")}
      placeholder={t("placeholder")}
      items={items}
      itemToString={(item) => item?.label ?? ""}
      selectedItem={items.find((item) => item.id === shown) ?? null}
      onChange={({ selectedItem }) => {
        const next = selectedItem?.id;
        if (next === shown) return;
        navigate(statisticsHref(base, { stage, team: next }), () =>
          setShown(next),
        );
      }}
    />
  );
}
