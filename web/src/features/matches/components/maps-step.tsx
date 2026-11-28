"use client";

import { useTranslations } from "next-intl";

import { Section } from "@/shared/ui/section";
import { VetoError } from "./veto-error";
import { VetoMapBoard } from "./veto-map-board";
import { VetoTurnArea } from "./veto-turn-area";
import { VetoUndo } from "./veto-undo";

type Props = {
  /** Passo feito, à vista para ver como terminou: só a grade. */
  done?: boolean;
};

/**
 * O passo Mapas (modo veto): o título com o desfazer ao lado, de quem é a
 * vez e o tempo, a grade do pool (cada mapa que saiu com o número do passo e
 * quem agiu; feito o passo, na ordem do veto) e o erro da última ação.
 */
export function MapsStep({ done = false }: Props) {
  const t = useTranslations("Match.steps");
  return (
    <Section title={t("maps")} action={done ? undefined : <VetoUndo />}>
      <VetoTurnArea turn={!done}>
        <VetoMapBoard ordered={done} />
      </VetoTurnArea>
      {!done && <VetoError />}
    </Section>
  );
}
