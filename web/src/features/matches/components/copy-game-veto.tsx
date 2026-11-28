"use client";

import { useTranslations } from "next-intl";

import { CopyButton } from "@/shared/ui/copy-button";
import { useLiveMatch } from "../hooks/use-live-match";
import { useVetoResult } from "../hooks/use-veto-result";

type Props = { number: number };

/**
 * Copia o veto de uma partida (mapa e campeões, uma linha) para colar no chat
 * do jogo, na partida da vez: só o ícone, com o nome na dica. Some enquanto o
 * veto dela não acabou e depois que ela é enviada (a partida enviada deixa de
 * ser a da vez).
 */
export function CopyGameVeto({ number }: Props) {
  const t = useTranslations("Match.veto.result");
  const { detail } = useLiveMatch();
  const text = useVetoResult(number);
  if (!detail.veto?.reportable || !text) return null;
  return (
    <CopyButton
      text={text}
      iconDescription={t("copyGame", { number })}
      align="left"
    />
  );
}
