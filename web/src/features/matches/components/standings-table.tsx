import { useTranslations } from "next-intl";
import { useTeamName } from "@/features/teams/hooks/use-team-name";
import { soloMember, teamLeft } from "@/features/teams/lib/team-name";
import { teamHref } from "@/features/teams/lib/team-path";
import { isSingle } from "@/features/tournaments/lib/format";
import type { components } from "@/shared/api/schema";
import { Avatar } from "@/shared/ui/avatar";
import { DataTable } from "@/shared/ui/data-table";
import { Link } from "@/shared/ui/link";
import { useMatchLabels } from "../hooks/use-match-labels";
import { eliminationOf, placementSeriesOf } from "../lib/standings";
import { DepartureTag } from "./departure-tag";
import styles from "./standings-table.module.scss";

type Schemas = components["schemas"];

type Props = {
  tenant: string;
  bracket: Schemas["TournamentBracket"];
  /** Slug do torneio: o endereço das séries e das páginas dos times. */
  tournament: string;
};

/**
 * A classificação da eliminação e da disputa de posições, quando o torneio
 * encerra: posição (empatados dividem a faixa, 5º–8º), o time (link para a
 * página dele; no duelo, para a pessoa) e o resultado (quem venceu o torneio, quem
 * desistiu ou saiu, e a série que eliminou cada um, com link; na disputa de
 * posições, a série de cada um, vencida ou perdida, ou "Sem adversário").
 * Antes disso, diz quando ela aparece.
 */
export function StandingsTable({ tenant, tournament, bracket }: Props) {
  const basePath = `/${tenant}/${tournament}/matches`;
  const t = useTranslations("Bracket.standings");
  const tBracket = useTranslations("Bracket");
  const { shortCode: code } = useMatchLabels(isSingle(bracket.format));
  const teamName = useTeamName();
  const byId = new Map(bracket.entrants.map((e) => [e.id, e]));
  const standings = bracket.status === "finished" ? bracket.standings : [];
  const placement = bracket.format.format === "placement";

  const rows = standings.map((s) => {
    const team = byId.get(s.team_id);
    const name = team ? teamName(team) : "";
    const solo = team ? soloMember(team) : null;
    // O campeão pode ter perdido uma série (a grande final, vindo de baixo):
    // não foi eliminado. Na disputa de posições, cada um tem a série dele.
    const champion = !placement && s.rank === 1 && s.tied === 1;
    const own = placement
      ? placementSeriesOf(bracket.matches, s.team_id)
      : undefined;
    const out = placement
      ? own === "alone"
        ? undefined
        : own
      : champion
        ? undefined
        : eliminationOf(bracket.matches, s.team_id);
    const outcome =
      own && own !== "alone" ? (own.won ? "won" : "lost") : "eliminated";
    const r = out?.match.result;
    const score =
      r && out
        ? r.walkover
          ? tBracket("walkover")
          : out.side === "a"
            ? `${r.a_wins} × ${r.b_wins}`
            : `${r.b_wins} × ${r.a_wins}`
        : "";
    return {
      id: String(s.team_id),
      search: name,
      // A página do time; no duelo, a da pessoa, se continua na comunidade.
      href: team ? teamHref(tenant, tournament, team) : undefined,
      cells: {
        rank:
          s.tied > 1
            ? t("range", { from: s.rank, to: s.rank + s.tied - 1 })
            : t("rank", { rank: s.rank }),
        player: (
          <span className={styles.player}>
            <Avatar src={solo?.avatar_url} name={name} />
            <span className={styles.name}>{name}</span>
          </span>
        ),
        result: (
          <span className={styles.result}>
            {champion && <span>{t("champion")}</span>}
            {team && (
              <DepartureTag withdrawn={team.withdrawn} left={teamLeft(team)} />
            )}
            {own === "alone" && <span>{t("alone")}</span>}
            {out && (
              <span>
                {t.rich(outcome, {
                  score,
                  match: () => (
                    <Link inline href={`${basePath}/${out.match.key}`}>
                      {code(out.match.key)}
                    </Link>
                  ),
                })}
              </span>
            )}
          </span>
        ),
      },
    };
  });

  return (
    // Sem título: o da página já é "Classificação".
    <DataTable
      label={t("title")}
      primaryColumn="player"
      columns={[
        { key: "rank", header: t("position") },
        { key: "player", header: t("player") },
        { key: "result", header: t("result") },
      ]}
      rows={rows}
      empty={{ text: t("empty") }}
    />
  );
}
