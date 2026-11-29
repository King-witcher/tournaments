import { useTranslations } from "next-intl";

import { MapThumbnail } from "@/features/maps/components/map-thumbnail";
import type { components } from "@/shared/api/schema";
import { cn } from "@/shared/lib/cn";
import type { DraftOrder } from "../lib/veto-order";
import styles from "./draft-game-row.module.scss";
import { SidePicks } from "./side-picks";

type Schemas = components["schemas"];

type Props = {
  veto: Schemas["VetoView"];
  game: Schemas["VetoGame"];
  viewerId: number | null;
  /** A ordem dos picks do draft (`draftOrder`). */
  picks: DraftOrder["picks"];
  /** A partida da vez no draft: em destaque. */
  current: boolean;
  /** Sem mapa, não guarda o lugar dele. */
  hideEmptyMap: boolean;
  /** O mapa jogado, com os campeões corrigidos. */
  played?: Schemas["GameDetail"];
};

/**
 * Uma partida no resumo do draft: [campeão de A] mapa [campeão de B], cada
 * campeão com o número do passo, onde há ordem. A que a série decidida não
 * jogou diz "Não jogada" embaixo do mapa: os campeões dela ficaram no veto.
 */
export function DraftGameRow({
  veto,
  game,
  viewerId,
  picks,
  current,
  hideEmptyMap,
  played,
}: Props) {
  const t = useTranslations("Match.games");
  const tDraft = useTranslations("Match.veto.draft");
  return (
    <tr className={cn(current && styles.current)}>
      <td>
        <SidePicks
          veto={veto}
          game={game}
          side="a"
          viewerId={viewerId}
          order={picks}
          played={{ game: played, as: "note" }}
        />
      </td>
      <th scope="row" className={styles.middle}>
        {(game.map || !hideEmptyMap) && (
          <span className={styles.map}>
            {game.map ? (
              <MapThumbnail slug={game.map.slug} />
            ) : (
              <span aria-hidden className={styles.noMap} />
            )}
          </span>
        )}
        <span className={styles.game}>{t("game", { number: game.game })}</span>
        {game.map && <span className={styles.mapName}>{game.map.name}</span>}
        {game.unplayed && (
          <span className={styles.unplayed}>{tDraft("unplayed")}</span>
        )}
      </th>
      <td>
        <SidePicks
          veto={veto}
          game={game}
          side="b"
          viewerId={viewerId}
          order={picks}
          played={{ game: played, as: "note" }}
        />
      </td>
    </tr>
  );
}
