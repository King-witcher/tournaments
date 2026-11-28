"use client";

import { useTranslations } from "next-intl";

import { shownNickname } from "@/features/members/lib/nickname";
import { vetoGameText, vetoResultText } from "../lib/veto-result";
import { useVetoBoard } from "./use-veto-board";

/**
 * O resultado do veto à vista, em texto para copiar; vazio sem nada ainda. Com
 * `game`, só o daquela partida; sem ele, o da série toda.
 */
export function useVetoResult(game?: number): string {
  const tGames = useTranslations("Match.games");
  const tMember = useTranslations("Member");
  const { veto, names } = useVetoBoard();
  if (!veto) return "";
  const labels = {
    names,
    game: (number: number) => tGames("game", { number }),
    nickname: (nickname: string) =>
      shownNickname(nickname, tMember("deletedAccount")),
  };
  if (game == null) return vetoResultText(veto, labels);
  const found = veto.games.find((g) => g.game === game);
  return found ? vetoGameText(found, veto.nameless, labels) : "";
}
