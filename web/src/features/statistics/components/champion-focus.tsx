import { useTranslations } from "next-intl";

import type { components } from "@/shared/api/schema";
import { ChartGrid } from "@/shared/ui/chart-grid";
import { ChartPanel } from "@/shared/ui/chart-panel";
import { RateRing, RateRings } from "@/shared/ui/rate-ring";
import { outcomeBars, slugsByName } from "../lib/bars";
import { FilterChart } from "./filter-chart";

type Champions = components["schemas"]["ChampionsStatistics"];

type Props = {
  champion: Champions["champions"][number];
  draftSeries: number;
  /** Vitórias e derrotas contra cada campeão (só no duelo). */
  matchups: Champions["matchups"];
  /** Um jogador ou time em perspectiva: o que ele bane e o que banem contra ele. */
  focus: boolean;
};

type Ring = {
  label: string;
  count: number;
  total: number;
  unit: "series" | "games";
};

/**
 * O campeão filtrado em anéis, com a amostra: presença e taxa de ban nas
 * séries com draft e a taxa de vitória (sem o espelho); com perspectiva, a
 * vitória dele com o campeão, quanto ele o bane e quanto o banem contra ele.
 * No duelo, ao lado, as vitórias e derrotas contra cada campeão adversário
 * (clicar filtra por ele).
 */
export function ChampionFocus({
  champion: c,
  draftSeries,
  matchups,
  focus,
}: Props) {
  const t = useTranslations("Statistics.champions");
  const tStats = useTranslations("Statistics");
  const rings: Ring[] = [
    ...(focus
      ? []
      : [
          {
            label: t("presence"),
            count: c.presence,
            total: draftSeries,
            unit: "series" as const,
          },
        ]),
    {
      label: t("winRate"),
      count: c.wins,
      total: c.decided,
      unit: "games" as const,
    },
    {
      label: t("banRate"),
      count: focus ? c.side_banned : c.banned,
      total: draftSeries,
      unit: "series" as const,
    },
    ...(focus
      ? [
          {
            label: t("bannedAgainstRate"),
            count: c.banned - c.side_banned,
            total: draftSeries,
            unit: "series" as const,
          },
        ]
      : []),
  ].filter((r) => r.total > 0);
  const labels = { wins: tStats("wins"), losses: tStats("losses") };
  const opponents = outcomeBars(
    matchups,
    labels,
    (m) => m.wins,
    (m) => m.wins + m.losses,
  );
  if (rings.length === 0 && opponents.length === 0) return null;

  return (
    <ChartGrid>
      {rings.length > 0 && (
        <ChartPanel title={c.name}>
          <RateRings>
            {rings.map((r) => (
              <RateRing
                key={r.label}
                label={r.label}
                count={r.count}
                total={r.total}
                detail={tStats(r.unit === "series" ? "ofSeries" : "ofGames", {
                  count: r.count,
                  total: r.total,
                })}
              />
            ))}
          </RateRings>
        </ChartPanel>
      )}
      {opponents.length > 0 && (
        <ChartPanel title={t("matchups")}>
          <FilterChart
            chart="stacked"
            label={t("matchups")}
            categoryTitle={t("opponent")}
            valueTitle={tStats("games")}
            tones={{ [labels.wins]: "positive", [labels.losses]: "negative" }}
            bars={opponents}
            param="champion"
            slugs={slugsByName(matchups)}
          />
        </ChartPanel>
      )}
    </ChartGrid>
  );
}
