"use client";

import { createContext, type ReactNode, useContext, useState } from "react";

import type { components } from "@/shared/api/schema";
import { focusIfLost } from "@/shared/lib/focus";
import { gameRowId, type MatchTarget } from "../lib/match-target";
import { GameCorrection } from "./game-correction";

type Schemas = components["schemas"];

/** Abre a correção da partida no lugar do alto do cartão. */
const EditContext = createContext<(() => void) | null>(null);

/** O "abrir a correção" da partida em volta (`GameEditable`). */
export function useEditGame() {
  const edit = useContext(EditContext);
  if (!edit) throw new Error("useEditGame fora de um GameEditable");
  return edit;
}

type Props = {
  target: MatchTarget;
  game: Schemas["GameDetail"];
  names: { a: string; b: string };
  maps: Schemas["Map"][];
  /** O alto do cartão, como está (o Server Component o monta). */
  children: ReactNode;
};

/**
 * O alto de uma partida enviada, que a organização troca pela correção
 * (`GameCorrection`) sem sair do lugar: cada campo onde o valor estava. Quem
 * abre é o "Corrigir" ou "Lançar outro resultado" das ações dela
 * (`useEditGame`); ao fechar, o foco volta ao passo da partida (o botão sumiu).
 */
export function GameEditable({ target, game, names, maps, children }: Props) {
  const [editing, setEditing] = useState(false);
  const close = () => {
    setEditing(false);
    focusIfLost(gameRowId(game.number));
  };
  if (editing) {
    return (
      <GameCorrection
        target={target}
        game={game}
        names={names}
        maps={maps}
        onClose={close}
      />
    );
  }
  return <EditContext value={() => setEditing(true)}>{children}</EditContext>;
}
