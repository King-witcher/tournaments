import { useTranslations } from "next-intl";

import { shownNickname } from "@/features/members/lib/nickname";
import { TeamName } from "@/features/teams/components/team-name";
import type { components } from "@/shared/api/schema";
import styles from "./match-lineups.module.scss";

type Team = components["schemas"]["Team"];

type Props = {
  tenant: string;
  tournament: string;
  detail: components["schemas"]["MatchDetail"];
};

/**
 * Nos times, quem joga por cada lado, embaixo do título da série (vale para a
 * série toda: o veto e cada partida): o nome do time, link para a página
 * dele, e os jogadores que continuam na comunidade, o capitão primeiro e
 * marcado em texto. No duelo, e no lado ainda sem time, nada.
 */
export function MatchLineups({ tenant, tournament, detail }: Props) {
  const t = useTranslations("Match.lineups");
  const tMember = useTranslations("Member");
  const sides = [detail.a, detail.b].filter(
    (team): team is Team => team != null && !team.solo,
  );
  if (sides.length === 0) return null;
  const players = (team: Team) =>
    team.members
      .filter((m) => !m.left)
      .map((m) => {
        const name = shownNickname(m.nickname, tMember("deletedAccount"));
        return m.user_id === team.captain ? t("captain", { name }) : name;
      })
      .join(", ");

  return (
    <dl className={styles.lineups} aria-label={t("label")}>
      {sides.map((team) => (
        <div key={team.id} className={styles.side}>
          <dt>
            <TeamName
              tenant={tenant}
              tournament={tournament}
              team={team}
              inline
            />
          </dt>
          <dd className={styles.players}>{players(team)}</dd>
        </div>
      ))}
    </dl>
  );
}
