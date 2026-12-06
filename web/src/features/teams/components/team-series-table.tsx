import { useTranslations } from "next-intl";

import { useMatchLabels } from "@/features/matches/hooks/use-match-labels";
import { isSingle } from "@/features/tournaments/lib/format";
import type { components } from "@/shared/api/schema";
import { DataTable } from "@/shared/ui/data-table";
import { Section } from "@/shared/ui/section";
import { TeamName } from "./team-name";

type Schemas = components["schemas"];
type Series = Schemas["TeamSeries"];

type Props = {
  tenant: string;
  slug: string;
  page: Schemas["TeamPage"];
};

/**
 * As séries do time na página dele, na ordem em que foram decididas e
 * depois as que faltam: o código (a linha abre a série), a rodada, o
 * adversário (link para a página dele, ou de onde ele vem) e o resultado do
 * ponto de vista do time (com o placar em mapas, ou o W.O.; enquanto corre,
 * o parcial).
 */
export function TeamSeriesTable({ tenant, slug, page }: Props) {
  const t = useTranslations("Team.page.series");
  const tBracket = useTranslations("Bracket");
  const labels = {
    single: useMatchLabels(true),
    other: useMatchLabels(false),
  };
  const opponents = new Map(page.opponents.map((team) => [team.id, team]));

  const result = ({ side, match: m }: Series) => {
    const r = m.result;
    const mine = (a: number, b: number) =>
      side === "a" ? { wins: a, losses: b } : { wins: b, losses: a };
    if (m.state === "completed" && r) {
      const outcome = t(
        r.winner == null ? "draw" : r.winner === side ? "won" : "lost",
      );
      if (r.walkover || r.a_wins == null || r.b_wins == null) {
        return t("walkover", { outcome });
      }
      return t("score", { outcome, ...mine(r.a_wins, r.b_wins) });
    }
    if (m.state === "ready") {
      return m.a_maps + m.b_maps > 0
        ? t("playing", mine(m.a_maps, m.b_maps))
        : t("ready");
    }
    return t("pending");
  };

  return (
    <Section title={t("title")}>
      <DataTable
        label={t("title")}
        searchable={false}
        columns={[
          { key: "match", header: t("match") },
          { key: "round", header: t("round"), secondary: true },
          { key: "opponent", header: t("opponent") },
          { key: "result", header: t("result") },
        ]}
        rows={page.series.map((s) => {
          const m = s.match;
          const { code, roundTitle, placeholder } = isSingle(s.format)
            ? labels.single
            : labels.other;
          const other = s.side === "a" ? m.b : m.a;
          const opponent =
            other.team_id != null ? opponents.get(other.team_id) : undefined;
          const round = roundTitle(m.part, m.round, s.part_rounds);
          return {
            id: m.key,
            href: `/${tenant}/${slug}/matches/${m.key}`,
            cells: {
              match: code(m.key),
              round:
                m.part === "losers"
                  ? `${tBracket("parts.losers")} · ${round}`
                  : round,
              opponent: opponent ? (
                <TeamName tenant={tenant} tournament={slug} team={opponent} />
              ) : (
                placeholder(other)
              ),
              result: result(s),
            },
          };
        })}
        empty={{ text: t("empty") }}
      />
    </Section>
  );
}
