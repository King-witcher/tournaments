"use client";

import { useTranslations } from "next-intl";

import { CopyButton } from "@/shared/ui/copy-button";
import { useLiveMatch } from "../hooks/use-live-match";
import { useVetoResult } from "../hooks/use-veto-result";

type Props = { number: number };

/**
 * Copia o veto de uma partida (o mapa e os campeões, numa linha) para colar
 * no chat do jogo: só o ícone, ao lado do nome do mapa no cartão, com o nome
 * na dica. Só na partida da vez e com o veto dela acabado; enviada, ela deixa
 * de ser a da vez e o botão some.
 */
export function CopyGameVeto({ number }: Props) {
  const t = useTranslations("Match.veto.result");
  const { detail } = useLiveMatch();
  const text = useVetoResult(number);
  const current = detail.next_game === number && detail.veto?.reportable;
  if (!current || !text) return null;
  return (
    <CopyButton
      text={text}
      size="sm"
      iconDescription={t("copyGame", { number })}
    />
  );
}
