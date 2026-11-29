import { useTranslations } from "next-intl";

import { ChampionPortrait } from "@/features/champions/components/champion-portrait";
import { shownNickname } from "@/features/members/lib/nickname";
import type { components } from "@/shared/api/schema";
import { cn } from "@/shared/lib/cn";
import { StatusTag } from "@/shared/ui/status-tag";
import { playedIn } from "../lib/played-champions";
import { perPlayer } from "../lib/veto";
import { type DraftOrder, draftPickKey } from "../lib/veto-order";
import { ChampionFigure } from "./champion-figure";
import styles from "./side-picks.module.scss";

type Schemas = components["schemas"];

type Props = {
  veto: Schemas["VetoView"];
  game: Schemas["VetoGame"];
  side: Schemas["Side"];
  viewerId: number | null;
  /**
   * `sm`: as partidas que faltam; `md`: o resumo do draft; `lg`: o cartão da
   * partida, com o retrato quadrado (`big`), por lado e por jogador.
   */
  size?: "sm" | "md" | "lg";
  /**
   * A ordem dos picks (`draftOrder`), no resumo do draft: o número do passo
   * e, no que o capitão fez por um colega, por quem.
   */
  order?: DraftOrder["picks"];
  /**
   * O mapa jogado (`GameDetail`), com os campeões que a organização corrigiu:
   * `champion` mostra o que jogou no lugar do pick, com "corrigido" (o
   * cartão da partida); `note`, o pick, com "jogou com X" embaixo (o
   * resumo do draft, que é o que se escolheu).
   */
  played?: { game: Schemas["GameDetail"] | undefined; as: "champion" | "note" };
};

/**
 * O campeão de um lado numa partida, só o retrato (o nome fica para o leitor de tela): no
 * duelo alternado, um (ou o quadro vazio, a escolher); no pick por jogador, um por
 * jogador, com quem está escolhendo agora, quem falta e quem já escolheu às cegas
 * (sem dizer o quê), com quem vê marcado como "Você" e o capitão marcado. Na sala
 * sem nomes (`nameless`), só os retratos: os lugares não têm dono. Com
 * `order`, embaixo de cada campeão, em texto discreto, o número do passo, o
 * sorteado e, quando o capitão escolheu por um colega, "por" ele ("6º · por
 * Ana"). Os dois lados espelhados: o retrato fica do lado do mapa (à direita
 * no lado A, à esquerda no B) e o texto do lado de fora.
 */
export function SidePicks({
  veto,
  game,
  side,
  viewerId,
  size = "md",
  order,
  played,
}: Props) {
  const t = useTranslations("Match.veto.draft");
  const tMember = useTranslations("Member");
  // Na partida que a série decidida não jogou, ninguém escolhe mais.
  const empty = game.unplayed ? t("noPick") : t("toPick");
  // O campeão do lugar e a linha da correção, se a organização corrigiu.
  const shown = (
    drafted: Schemas["ChampionRef"] | null | undefined,
    userId: number | null,
  ) => {
    const fixed = drafted && playedIn(played?.game, side, userId);
    if (!fixed || fixed.slug === drafted.slug) return { champion: drafted };
    return played?.as === "champion"
      ? { champion: fixed, note: t("corrected") }
      : { champion: drafted, note: t("playedAs", { champion: fixed.name }) };
  };
  if (!perPlayer(veto)) {
    const step = order?.[draftPickKey(game.game, side)];
    const { champion, note } = shown(game[`pick_${side}`], null);
    return (
      <ChampionFigure
        champion={champion}
        empty={empty}
        order={step?.order}
        drawn={step?.drawn}
        note={note}
        size={size}
      />
    );
  }
  const nick = (n: string) => shownNickname(n, tMember("deletedAccount"));
  // Nos picks alternados, só está escolhendo o lado da vez, na partida da vez.
  const turn = veto.turn;
  const choosing =
    turn?.action === "team_pick" &&
    (turn.pick_for == null ||
      (turn.pick_for === game.game && turn.sides.includes(side)));
  const players = [
    ...game.team_picks
      .filter((p) => p.side === side)
      .map((p) => ({
        id: p.user_id,
        nickname: p.nickname,
        ...shown(p.champion, p.user_id),
        drawn: p.timeout,
        status: null,
      })),
    ...game.hidden_picks
      .filter((p) => p.side === side)
      .map((p) => ({
        id: p.user_id,
        nickname: p.nickname,
        champion: null,
        note: undefined,
        drawn: false,
        status: "hidden" as const,
      })),
    ...veto.missing
      .filter((p) => p.side === side && p.games.includes(game.game))
      .map((p) => ({
        id: p.user_id,
        nickname: p.nickname,
        champion: null,
        note: undefined,
        drawn: false,
        status: choosing ? ("choosing" as const) : null,
      })),
  ];
  // O que vem embaixo do campeão escolhido: "6º · sorteado", "5º · por Ana".
  const detail = (userId: number, drawn: boolean, note?: string) => {
    const step = order?.[draftPickKey(game.game, side, userId)];
    return [
      step?.order != null && t("order", { order: step.order }),
      drawn && t("drawn"),
      step?.by != null && t("pickedBy", { name: nick(step.by) }),
      note,
    ]
      .filter(Boolean)
      .join(" · ");
  };
  if (players.length === 0) {
    return <ChampionFigure champion={null} empty={empty} size={size} />;
  }
  return (
    <ul className={cn(styles.players, styles[size], styles[side])}>
      {players.map((p) => (
        <li
          key={p.id}
          className={cn(styles.player, p.id === viewerId && styles.you)}
        >
          <span className={styles.portrait}>
            {p.champion ? (
              <ChampionPortrait
                slug={p.champion.slug}
                name={p.champion.name}
                shape={size === "lg" ? "big" : "roster"}
              />
            ) : (
              <span aria-hidden className={styles.placeholder} />
            )}
          </span>
          <div className={styles.text}>
            {!veto.nameless && (
              <div className={styles.nick}>
                {nick(p.nickname)}
                {p.id === viewerId && (
                  <StatusTag status="neutral" size="sm">
                    {t("you")}
                  </StatusTag>
                )}
                {veto.captains.includes(p.id) && (
                  <span className={styles.captain}>{t("captain")}</span>
                )}
              </div>
            )}
            {p.status && (
              <span
                className={cn(
                  styles.status,
                  p.status === "choosing" && styles.choosing,
                )}
              >
                {t(p.status)}
              </span>
            )}
            {p.champion && detail(p.id, p.drawn, p.note) && (
              <span className={styles.status}>
                {detail(p.id, p.drawn, p.note)}
              </span>
            )}
          </div>
        </li>
      ))}
    </ul>
  );
}
