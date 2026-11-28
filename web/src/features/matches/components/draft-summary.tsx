"use client";

import { useTranslations } from "next-intl";

import { StatusTag } from "@/shared/ui/status-tag";
import { useVetoBoard } from "../hooks/use-veto-board";
import { gameDrafted } from "../lib/match-steps";
import { draftOrder } from "../lib/veto-order";
import { ChampionFigure } from "./champion-figure";
import { DraftGameRow } from "./draft-game-row";
import styles from "./draft-summary.module.scss";

/**
 * O draft da série pela proximidade, sem relatório de texto: uma coluna por
 * lado sob o próprio nome (o de quem vê com "Você") e, entre elas, os bans e
 * cada partida (o mapa no meio, o campeão de cada lado ao lado dele).
 * `current` destaca a partida da vez. Cada ban e cada pick leva o número do
 * passo no draft, contado junto ("1º" a "4º" nos bans, "5º" em diante nos
 * picks), menos os picks às cegas, feitos ao mesmo tempo; o que o capitão
 * escolheu por um colega diz por quem.
 */
export function DraftSummary({
  current,
  onlyDrafted = false,
}: {
  current?: number;
  /** Sem as partidas sem campeão: a que a série decidida não chegou a jogar. */
  onlyDrafted?: boolean;
}) {
  const t = useTranslations("Match.veto.draft");
  const { veto, mine, names, viewerId, hideEmptyMaps } = useVetoBoard();
  if (!veto) return null;
  const head = (side: "a" | "b") => (
    <th scope="col">
      <div className={styles.side}>
        {names[side]}
        {mine === side && (
          <StatusTag status="neutral" size="sm">
            {t("you")}
          </StatusTag>
        )}
      </div>
    </th>
  );
  const order = draftOrder(veto);
  const bans = (side: "a" | "b") => (
    <ul className={styles.bans}>
      {veto.bans.map(
        (b, i) =>
          b.side === side && (
            <li key={b.champion.slug}>
              <ChampionFigure
                champion={b.champion}
                banned
                drawn={b.timeout}
                order={order.bans[i]?.order}
                size="sm"
              />
            </li>
          ),
      )}
    </ul>
  );

  return (
    <table className={styles.table}>
      <caption className={styles.srOnly}>{t("caption")}</caption>
      <thead>
        <tr>
          {head("a")}
          <th scope="col">
            <span className={styles.srOnly}>{t("gameColumn")}</span>
          </th>
          {head("b")}
        </tr>
      </thead>
      <tbody>
        {veto.bans.length > 0 && (
          <tr>
            <td>{bans("a")}</td>
            <th scope="row" className={styles.middle}>
              {t("bans")}
            </th>
            <td>{bans("b")}</td>
          </tr>
        )}
        {veto.games
          .filter((g) => !onlyDrafted || gameDrafted(g))
          .map((g) => (
            <DraftGameRow
              key={g.game}
              veto={veto}
              game={g}
              viewerId={viewerId}
              picks={order.picks}
              current={g.game === current}
              hideEmptyMap={hideEmptyMaps}
            />
          ))}
      </tbody>
    </table>
  );
}
