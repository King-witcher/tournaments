"use client";

import { useTranslations } from "next-intl";

import type { components } from "@/shared/api/schema";
import { Stack } from "@/shared/ui/carbon/stack";
import { Notice } from "@/shared/ui/notice";
import { useLiveMatch } from "../hooks/use-live-match";
import type { MatchTarget } from "../lib/match-target";
import { championOptions, championSlots } from "../lib/played-champions";
import { GameForm } from "./game-form";

type Schemas = components["schemas"];

type Props = {
  target: MatchTarget;
  game: Schemas["GameDetail"];
  names: { a: string; b: string };
  maps: Schemas["Map"][];
  onClose: () => void;
};

/**
 * A organização lança outro resultado ou corrige uma partida enviada, no
 * lugar do alto do cartão: com o draft, cada campo fica onde o valor estava
 * (o campeão de cada lado na coluna dele, o mapa no meio, os frags embaixo);
 * sem ele, o formulário de sempre. Os avisos dizem o que a correção mexe.
 */
export function GameCorrection({ target, game, names, maps, onClose }: Props) {
  const t = useTranslations("Match.gameOrganizer");
  const tForm = useTranslations("Match.form");
  const { detail } = useLiveMatch();
  const veto = detail.veto;
  const slots = championSlots(
    veto?.games.find((g) => g.game === game.number),
    game,
  );
  return (
    <Stack gap={5}>
      {game.status === "confirmed" && (
        <Notice kind="info">{t("correctHint")}</Notice>
      )}
      {slots.length > 0 && <Notice kind="info">{t("championsHint")}</Notice>}
      <GameForm
        target={target}
        number={game.number}
        mode="organizer"
        names={names}
        maps={maps}
        initial={{
          map: game.map?.slug ?? "",
          a: game.a_frags ?? null,
          b: game.b_frags ?? null,
        }}
        champions={
          slots.length > 0
            ? { slots, options: championOptions(veto?.champions ?? [], slots) }
            : undefined
        }
        submitLabel={tForm("save", { number: game.number })}
        onDone={onClose}
        onCancel={onClose}
        focusOnMount
      />
    </Stack>
  );
}
