"use client";

import { useTranslations } from "next-intl";
import { useCallback } from "react";

import { useVetoBoard } from "../hooks/use-veto-board";
import {
  nextMapPickGame,
  type PoolMapState,
  poolStates,
  type TileState,
} from "../lib/veto";
import { mapStepOrder, type StepOrder } from "../lib/veto-order";
import styles from "./veto-map-board.module.scss";
import { VetoTile } from "./veto-tile";

const TILE: Record<PoolMapState["kind"], TileState> = {
  available: "available",
  banned: "banned",
  picked: "picked",
  decider: "picked",
  kept: "picked",
};

type Props = {
  /**
   * O veto de mapas acabou e não anda mais na tela: os mapas na ordem em que
   * saíram (os passos, depois o decisivo ou os que sobraram, pela partida).
   * Sem ele, a ordem do pool, para nada pular de lugar durante o veto.
   */
  ordered?: boolean;
};

/**
 * O veto de mapas (modo veto): o pool em cartões com a imagem, o banido e o
 * escolhido marcados, cada um com o número do passo, o lado que agiu, a
 * partida no escolhido e "sorteado" quando o tempo acabou ("1º · Time A",
 * "3º · Time B · Partida 1"; no decisivo e no que sobrou na série par, só
 * "Partida N"), e, na vez de quem vê, os que sobraram como botões de banir ou
 * escolher. O leitor de tela ouve o mesmo por extenso ("Passo 1. Banido por
 * Time A").
 */
export function VetoMapBoard({ ordered = false }: Props) {
  const t = useTranslations("Match.veto.maps");
  const tGame = useTranslations("Match.games");
  const { veto, bestOf, names, pending, actions } = useVetoBoard();
  const { step } = actions;
  const choose = useCallback((map: string) => step({ map }), [step]);
  if (!veto) return null;
  const states = poolStates(veto, bestOf);
  const orders = mapStepOrder(veto);
  const stepOf: Record<string, StepOrder> = {};
  veto.map_steps.forEach((s, i) => {
    stepOf[s.map.slug] = orders[i];
  });
  const kind: "pick" | "ban" = veto.turn?.action === "pick" ? "pick" : "ban";

  // Os passos na ordem; depois o decisivo e os que sobraram, pela partida.
  const rank = (slug: string) => {
    const s = states[slug];
    if (stepOf[slug]) return stepOf[slug].order;
    return veto.pool.length + ("game" in s ? s.game : veto.pool.length);
  };
  const maps = ordered
    ? [...veto.pool].sort((x, y) => rank(x.slug) - rank(y.slug))
    : veto.pool;

  const note = (s: PoolMapState, o: StepOrder | undefined) => {
    if (s.kind === "available") return undefined;
    if (s.kind === "decider" || s.kind === "kept" || !o) {
      return "game" in s ? tGame("game", { number: s.game }) : undefined;
    }
    return [
      t("order", { order: o.order }),
      names[s.side],
      s.kind === "picked" && tGame("game", { number: s.game }),
      o.drawn && t("drawn"),
    ]
      .filter(Boolean)
      .join(" · ");
  };

  const describe = (s: PoolMapState, o: StepOrder | undefined) => {
    const order = o?.order ?? 0;
    const drawn = o?.drawn ? "yes" : "no";
    switch (s.kind) {
      case "banned":
        return t("banned", { order, name: names[s.side], drawn });
      case "picked":
        return t("picked", {
          order,
          game: s.game,
          name: names[s.side],
          drawn,
        });
      case "decider":
        return t("decider", { game: s.game });
      case "kept":
        return t("kept", { game: s.game });
      case "available":
        return undefined;
    }
  };

  return (
    <div className={styles.board}>
      <ul className={styles.maps}>
        {maps.map((m) => {
          const state = states[m.slug];
          const order = stepOf[m.slug];
          const option = veto.options.includes(m.slug);
          return (
            <VetoTile
              key={m.slug}
              slug={m.slug}
              name={m.name}
              state={TILE[state.kind]}
              note={note(state, order)}
              described={describe(state, order)}
              {...(option && {
                action: kind,
                actionText: t(kind),
                actionLabel:
                  kind === "pick"
                    ? t("pickMap", {
                        map: m.name,
                        game: nextMapPickGame(veto),
                      })
                    : t("banMap", { map: m.name }),
                disabled: pending != null,
                onAction: choose,
              })}
            />
          );
        })}
      </ul>
    </div>
  );
}
