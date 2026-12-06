"use client";

import { useLocale, useTranslations } from "next-intl";

import { useMatchLabels } from "@/features/matches/hooks/use-match-labels";
import { waitingKey } from "@/features/matches/lib/status";
import { useTeamName } from "@/features/teams/hooks/use-team-name";
import { localizedName } from "@/features/tournaments/lib/localize";
import { LinkTile } from "@/shared/ui/link-tile";
import type { OngoingSeries } from "../hooks/use-bell-tasks";
import styles from "./notification-tile.module.scss";

/**
 * Uma série em andamento no sininho, no formato das notificações: o tile
 * leva a ela, com o código e o adversário, o que ela espera ("Veto em
 * andamento", "Aguardando o capitão") e o torneio.
 */
export function OngoingTile({
  series: { path, entry, next },
}: {
  series: OngoingSeries;
}) {
  const t = useTranslations("Notifications.bell");
  const tBracket = useTranslations("Bracket");
  const locale = useLocale();
  const { code } = useMatchLabels(next.single);
  const teamName = useTeamName();
  const waiting = waitingKey(next);
  return (
    <LinkTile
      href={path}
      title={
        next.opponent
          ? t("ongoingSeries", {
              match: code(next.key),
              opponent: teamName(next.opponent),
            })
          : code(next.key)
      }
      meta={
        <>
          {waiting && <span className={styles.body}>{tBracket(waiting)}</span>}
          <span className={styles.context}>
            {localizedName(entry.tournament, locale)}
          </span>
        </>
      }
    />
  );
}
