import { useLocale, useTranslations } from "next-intl";

import { formatPercent } from "@/features/ratings/lib/format-percent";
import type { components } from "@/shared/api/schema";
import { ChartGrid } from "@/shared/ui/chart-grid";
import { ChartPanel } from "@/shared/ui/chart-panel";
import { DonutChart, type DonutChartSlice } from "@/shared/ui/donut-chart";
import { NumberTile, NumberTiles } from "@/shared/ui/number-tile";
import { Section } from "@/shared/ui/section";
import { TOP_SLICES } from "../lib/bars";

type Props = {
  summary: components["schemas"]["Summary"];
  champions: components["schemas"]["ChampionStatistics"][];
};

/**
 * "Resumo": os números grandes (séries com o placar mais comum, partidas com
 * os W.O., até a última partida, viradas e "O favorito vence") e a rosca dos
 * placares. Com um jogador ou time em perspectiva (`record`), o recorde dele
 * nas séries e nas partidas, os placares do ponto de vista dele e a rosca dos
 * campeões que ele joga (os 5 mais e "Outros").
 */
export function SummarySection({ summary: s, champions }: Props) {
  const t = useTranslations("Statistics.summary");
  const tStats = useTranslations("Statistics");
  const locale = useLocale();
  const number = (n: number) => n.toLocaleString(locale);
  const percent = (r: { count: number; of: number }) =>
    formatPercent(r.count, r.of, locale);
  const record = s.record;
  const common = s.scores[0];

  const scores: DonutChartSlice[] = record
    ? record.scores.map((x) => ({
        group: t("scoreValue", { winner: x.won, loser: x.lost }),
        value: x.count,
      }))
    : s.scores.map((x) => ({
        group: t("scoreValue", { winner: x.winner, loser: x.loser }),
        value: x.count,
      }));
  const played = record
    ? [...champions]
        .filter((c) => c.picked > 0)
        .sort((a, b) => b.picked - a.picked)
    : [];
  // "Outros" só junta dois ou mais: um campeão a mais aparece com o nome.
  const shownSlices =
    played.length > TOP_SLICES + 1 ? TOP_SLICES : played.length;
  const others = played
    .slice(shownSlices)
    .reduce((sum, c) => sum + c.picked, 0);
  const championSlices: DonutChartSlice[] = [
    ...played
      .slice(0, shownSlices)
      .map((c) => ({ group: c.name, value: c.picked })),
    ...(others > 0 ? [{ group: t("others"), value: others }] : []),
  ];
  const seriesPlayed = record
    ? record.series_won + record.series_lost + record.series_drawn
    : 0;
  const gamesPlayed = record ? record.games_won + record.games_lost : 0;

  return (
    <Section title={t("title")}>
      <NumberTiles label={t("title")}>
        {record ? (
          <>
            <NumberTile
              label={t("series")}
              value={t("record", {
                wins: record.series_won,
                losses: record.series_lost,
              })}
              detail={
                record.series_drawn > 0
                  ? t("draws", { count: record.series_drawn })
                  : seriesPlayed > 0 &&
                    t("winRate", {
                      percent: percent({
                        count: record.series_won,
                        of: seriesPlayed,
                      }),
                    })
              }
            />
            <NumberTile
              label={t("games")}
              value={t("record", {
                wins: record.games_won,
                losses: record.games_lost,
              })}
              detail={
                gamesPlayed > 0 &&
                t("winRate", {
                  percent: percent({
                    count: record.games_won,
                    of: gamesPlayed,
                  }),
                })
              }
            />
          </>
        ) : (
          <>
            <NumberTile
              label={t("series")}
              value={number(s.series)}
              detail={
                common &&
                t("commonScore", { winner: common.winner, loser: common.loser })
              }
            />
            <NumberTile
              label={t("games")}
              value={number(s.games)}
              detail={t("walkovers", { count: s.walkovers })}
            />
          </>
        )}
        {s.full_length.of > 0 && (
          <NumberTile
            label={t("fullLength")}
            value={percent(s.full_length)}
            detail={tStats("ofSeries", {
              count: s.full_length.count,
              total: s.full_length.of,
            })}
          />
        )}
        {s.comebacks.of > 0 && (
          <NumberTile
            label={t("comebacks")}
            value={percent(s.comebacks)}
            detail={t("comebacksDetail", s.comebacks)}
          />
        )}
        {s.favorite_wins.of > 0 && (
          <NumberTile
            label={t("favorite")}
            value={percent(s.favorite_wins)}
            detail={t("favoriteDetail", s.favorite_wins)}
          />
        )}
      </NumberTiles>
      {(scores.length > 1 || championSlices.length > 1) && (
        <ChartGrid>
          {scores.length > 1 && (
            <ChartPanel title={t("scores")}>
              <DonutChart
                label={t("scores")}
                centerLabel={t("series")}
                categoryTitle={t("score")}
                slices={scores}
              />
            </ChartPanel>
          )}
          {championSlices.length > 1 && (
            <ChartPanel title={t("champions")}>
              <DonutChart
                label={t("champions")}
                centerLabel={tStats("games")}
                categoryTitle={tStats("champions.champion")}
                slices={championSlices}
                tones={{ [t("others")]: "neutral" }}
              />
            </ChartPanel>
          )}
        </ChartGrid>
      )}
    </Section>
  );
}
