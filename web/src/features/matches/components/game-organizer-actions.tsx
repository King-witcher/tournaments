"use client";

import { useTranslations } from "next-intl";

import { useRouter } from "@/i18n/navigation";
import { api } from "@/shared/api/client";
import type { components } from "@/shared/api/schema";
import { useApiAction } from "@/shared/api/use-api-action";
import { focusIfLost } from "@/shared/lib/focus";
import { Button, type ButtonKind } from "@/shared/ui/button";
import { ErrorText } from "@/shared/ui/error-text";
import { useMarkMine } from "../hooks/use-live-match";
import { gameParams, gameRowId, type MatchTarget } from "../lib/match-target";
import { useEditGame } from "./game-editable";
import styles from "./game-organizer-actions.module.scss";
import { GameOrganizerMenu } from "./game-organizer-menu";

type Schemas = components["schemas"];

type Props = {
  target: MatchTarget;
  game: Schemas["GameDetail"];
  /** Quem vê já tem o "confirmar" de jogador nesta partida. */
  responds: boolean;
  /** É a última partida da série: a única que pode ser anulada. */
  last: boolean;
};

/**
 * Para organizer e owner, numa partida enviada, na linha das ações de
 * jogador. Na contestada, tudo à vista: com resultado proposto, aceitar
 * (o primário), manter e lançar outro; sem ele, lançar outro é o primário;
 * anular fica no fim (`GameOrganizerMenu`). Nas outras, confirmar agora a
 * pendente e, no ⋯, o raro. Outro resultado e a correção abrem o formulário no
 * lugar do alto do cartão (`GameEditable`).
 */
export function GameOrganizerActions({ target, game, responds, last }: Props) {
  const t = useTranslations("Match.gameOrganizer");
  const tRespond = useTranslations("Match.respond");
  const router = useRouter();
  const markMine = useMarkMine();
  const onEdit = useEditGame();
  const { runAs, buttonFor, pending, error } = useApiAction();
  const contested = game.status === "contested";
  const proposal = game.contest_proposal;
  const done = () => {
    markMine();
    router.refresh();
    focusIfLost(gameRowId(game.number));
  };
  // Tela para trás (o jogador já confirmou): mostra o estado de agora.
  const stale = () => router.refresh();
  const params = gameParams(target, game.number);
  const confirm = () =>
    runAs(
      "confirm",
      () =>
        api.POST(
          "/tenants/{slug}/tournaments/{tournament}/matches/{match}/games/{game}/confirm",
          { params },
        ),
      done,
      stale,
    );
  const acceptProposal = (p: Schemas["ContestProposal"]) =>
    runAs(
      "accept",
      () =>
        api.PUT(
          "/tenants/{slug}/tournaments/{tournament}/matches/{match}/games/{game}",
          {
            params,
            body: {
              game: {
                map: p.map.slug,
                a_frags: p.a_frags,
                b_frags: p.b_frags,
              },
            },
          },
        ),
      done,
      stale,
    );

  const other = (kind: ButtonKind) => (
    <Button size="sm" kind={kind} disabled={pending} onClick={onEdit}>
      {t("other")}
    </Button>
  );

  return (
    <div className={styles.actions}>
      {proposal && (
        <Button
          size="sm"
          {...buttonFor("accept")}
          onClick={() => acceptProposal(proposal)}
        >
          {tRespond("acceptContest")}
        </Button>
      )}
      {contested && !proposal && other("primary")}
      {contested && (
        <Button
          size="sm"
          kind="tertiary"
          {...buttonFor("confirm")}
          onClick={confirm}
        >
          {t("keep")}
        </Button>
      )}
      {contested && proposal && other("tertiary")}
      {game.status === "pending" && !responds && (
        <Button size="sm" {...buttonFor("confirm")} onClick={confirm}>
          {t("confirmNow")}
        </Button>
      )}
      <GameOrganizerMenu
        target={target}
        game={game}
        last={last}
        onEdit={onEdit}
      />
      {error && (
        <div className={styles.error}>
          <ErrorText>{error}</ErrorText>
        </div>
      )}
    </div>
  );
}
