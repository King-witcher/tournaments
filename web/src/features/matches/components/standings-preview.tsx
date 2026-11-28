import { useTranslations } from "next-intl";

import { useTeamName } from "@/features/teams/hooks/use-team-name";
import { soloMember } from "@/features/teams/lib/team-name";
import type { components } from "@/shared/api/schema";
import { Avatar } from "@/shared/ui/avatar";
import { DataTable } from "@/shared/ui/data-table";
import { Link } from "@/shared/ui/link";
import { Section } from "@/shared/ui/section";
import { StatusTag } from "@/shared/ui/status-tag";
import { useStandingNumbers } from "./standing-numbers";
import styles from "./table-standings.module.scss";

type Schemas = components["schemas"];

/** Quantas linhas do topo aparecem; a de quem vê entra no fim se ficar fora. */
export const PREVIEW_ROWS = 5;

type Props = {
  bracket: Schemas["TournamentBracket"];
  /** O time de quem vê, para a linha dele aparecer mesmo fora do topo. */
  myTeam?: number;
  /** A seção Classificação, com a tabela inteira. */
  standingsHref: string;
};

/**
 * Na Visão geral, com o round robin ou o suíço em andamento, o topo da
 * classificação de agora: posição, o time, os pontos (suíço) e as séries;
 * a linha de quem vê entra no fim quando fica fora do topo, com "Você". O
 * resto (desempates, saldos, situação) fica na seção Classificação, no link.
 */
export function StandingsPreview({ bracket, myTeam, standingsHref }: Props) {
  const t = useTranslations("Bracket.table");
  const tOverview = useTranslations("Tournament.overview");
  const teamName = useTeamName();
  const numbers = useStandingNumbers(bracket.format.best_of);
  const all = bracket.table ?? [];
  if (all.length === 0) return null;

  const swiss = bracket.format.format === "swiss";
  const byId = new Map(bracket.entrants.map((e) => [e.id, e]));
  const top = all.slice(0, PREVIEW_ROWS);
  const mine = all.find((r) => r.team_id === myTeam);
  const rows = mine && !top.includes(mine) ? [...top, mine] : top;

  return (
    <Section
      title={t("title")}
      action={<Link href={standingsHref}>{tOverview("seeStandings")}</Link>}
    >
      <DataTable
        label={t("title")}
        size="sm"
        searchable={false}
        paginated={false}
        primaryColumn="team"
        columns={[
          { key: "position", header: t("position") },
          { key: "team", header: t("team") },
          ...(swiss ? [{ key: "points", header: t("points") }] : []),
          { key: "record", header: t("record") },
        ]}
        rows={rows.map((r) => {
          const team = byId.get(r.team_id);
          const name = team ? teamName(team) : "";
          const solo = team ? soloMember(team) : null;
          return {
            id: String(r.team_id),
            cells: {
              position: t("place", { position: r.position }),
              team: (
                <span className={styles.team}>
                  <Avatar src={solo?.avatar_url} name={name} />
                  <span className={styles.name}>{name}</span>
                  {r.team_id === myTeam && (
                    <StatusTag status="neutral" size="sm">
                      {tOverview("you")}
                    </StatusTag>
                  )}
                </span>
              ),
              points: String(r.points),
              record: numbers(r).record,
            },
          };
        })}
        empty={{ text: t("empty") }}
      />
    </Section>
  );
}
