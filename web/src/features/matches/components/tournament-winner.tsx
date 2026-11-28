import { useTranslations } from "next-intl";

import { MemberLink } from "@/features/members/components/member-link";
import { useTeamName } from "@/features/teams/hooks/use-team-name";
import { soloMember } from "@/features/teams/lib/team-name";
import type { components } from "@/shared/api/schema";
import { Avatar } from "@/shared/ui/avatar";
import { Link } from "@/shared/ui/link";
import { Section } from "@/shared/ui/section";
import { finalMatch } from "../lib/final-match";
import styles from "./tournament-winner.module.scss";

type Schemas = components["schemas"];

type Props = {
  tenant: string;
  /** Slug do torneio. */
  tournament: string;
  /** A chave da última fase, com o torneio encerrado. */
  bracket: Schemas["TournamentBracket"];
  /** A seção Classificação, com todas as posições. */
  standingsHref: string;
};

/**
 * Na Visão geral do torneio encerrado, no topo: quem venceu, com o nome em
 * destaque (a hierarquia é só do tipo, sem troféu nem cor), os jogadores do
 * time no TDM (o elenco de agora, quem saiu fora), a série da final com o
 * placar (na eliminação e na disputa de posições; no round robin e no suíço
 * não há final) e, embaixo, o 2º e o 3º (dois 3º na eliminação simples, que
 * não disputa o 3º lugar). O resto, na Classificação. Os nomes e o jogador
 * do duelo levam à página da pessoa.
 */
export function TournamentWinner({
  tenant,
  tournament,
  bracket,
  standingsHref,
}: Props) {
  const t = useTranslations("Tournament.winner");
  const tBracket = useTranslations("Bracket");
  const teamName = useTeamName();
  const teams = new Map(
    [...bracket.entrants, ...bracket.other_teams].map((e) => [e.id, e]),
  );
  const first = bracket.standings_final.find(
    (s) => s.rank === 1 && s.tied === 1,
  );
  const winner = first && teams.get(first.team_id);
  if (!winner) return null;

  const solo = soloMember(winner);
  const players = solo ? [] : winner.members.filter((m) => !m.left);
  const podium = bracket.standings_final.filter(
    (s) => s.rank === 2 || s.rank === 3,
  );
  const final = finalMatch(bracket);
  const finalText = () => {
    const r = final?.result;
    if (!final || !r) return null;
    const side = final.a.team_id === winner.id ? "a" : "b";
    const other = side === "a" ? final.b : final.a;
    const loser = other.team_id != null ? teams.get(other.team_id) : undefined;
    const score = r.walkover
      ? tBracket("walkover")
      : side === "a"
        ? `${r.a_wins} × ${r.b_wins}`
        : `${r.b_wins} × ${r.a_wins}`;
    return t.rich("final", {
      score,
      opponent: loser ? teamName(loser) : "",
      match: (chunks) => (
        <Link inline href={`/${tenant}/${tournament}/matches/${final.key}`}>
          {chunks}
        </Link>
      ),
    });
  };

  return (
    <Section
      title={t("title")}
      action={<Link href={standingsHref}>{t("seeStandings")}</Link>}
    >
      <div className={styles.winner}>
        <p className={styles.name}>
          {solo && !solo.left ? (
            <MemberLink
              tenant={tenant}
              userId={solo.user_id}
              className={styles.nameLink}
            >
              {teamName(winner)}
            </MemberLink>
          ) : (
            teamName(winner)
          )}
        </p>
        {players.length > 0 && (
          <ul className={styles.players} aria-label={t("players")}>
            {players.map((m) => (
              <li key={m.user_id} className={styles.player}>
                <Avatar src={m.avatar_url} name={m.nickname} />
                <MemberLink tenant={tenant} userId={m.user_id}>
                  {m.nickname}
                </MemberLink>
              </li>
            ))}
          </ul>
        )}
        {final && <p className={styles.final}>{finalText()}</p>}
      </div>
      {podium.length > 0 && (
        <dl className={styles.podium}>
          {podium.map((s) => {
            const team = teams.get(s.team_id);
            return (
              <div key={s.team_id} className={styles.place}>
                <dt>{tBracket("standings.rank", { rank: s.rank })}</dt>
                <dd>{team ? teamName(team) : ""}</dd>
              </div>
            );
          })}
        </dl>
      )}
    </Section>
  );
}
