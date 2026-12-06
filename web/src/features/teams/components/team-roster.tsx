import { useTranslations } from "next-intl";

import { MemberLink } from "@/features/members/components/member-link";
import { shownNickname } from "@/features/members/lib/nickname";
import type { components } from "@/shared/api/schema";
import { Avatar } from "@/shared/ui/avatar";
import { Section } from "@/shared/ui/section";
import styles from "./team-roster.module.scss";

type Schemas = components["schemas"];
type TeamMember = Schemas["TeamMember"];

type Props = {
  tenant: string;
  page: Schemas["TeamPage"];
};

/**
 * Os jogadores do time na página dele: avatar e apelido (link para a pessoa;
 * quem saiu da comunidade, sem link e com "saiu"), o capitão primeiro e
 * marcado em texto, lado a lado. Embaixo, quem já jogou pelo time e não está
 * mais nele (substituído, tirado ou levado a outro time).
 */
export function TeamRoster({ tenant, page }: Props) {
  const t = useTranslations("Team.page.players");
  const tMember = useTranslations("Member");
  const list = (members: TeamMember[], captain?: number) => (
    <ul className={styles.players}>
      {members.map((m) => {
        const name = shownNickname(m.nickname, tMember("deletedAccount"));
        return (
          <li key={m.user_id} className={styles.player}>
            <Avatar src={m.avatar_url} name={name} />
            {m.left ? (
              name
            ) : (
              <MemberLink tenant={tenant} userId={m.user_id}>
                {name}
              </MemberLink>
            )}
            {m.user_id === captain && (
              <span className={styles.note}>{t("captain")}</span>
            )}
            {m.left && <span className={styles.note}>{t("left")}</span>}
          </li>
        );
      })}
    </ul>
  );

  return (
    <Section title={t("title")}>
      {list(page.team.members, page.team.captain)}
      {page.former_players.length > 0 && (
        <Section level={3} title={t("former")}>
          {list(page.former_players)}
        </Section>
      )}
    </Section>
  );
}
