import { useTranslations } from "next-intl";

import type { components } from "@/shared/api/schema";
import { ChartGrid } from "@/shared/ui/chart-grid";
import { ChartPanel } from "@/shared/ui/chart-panel";
import { Section } from "@/shared/ui/section";
import {
  countBars,
  MIN_SAMPLE,
  outcomeBars,
  rateBars,
  slugsByName,
} from "../lib/bars";
import type { StatisticsScope } from "../lib/scope";
import { ChampionFocus } from "./champion-focus";
import { FilterChart } from "./filter-chart";

type Champions = components["schemas"]["ChampionsStatistics"];
type Champion = Champions["champions"][number];

type Props = {
  champions: Champions;
  scope: StatisticsScope;
};

/**
 * "Campeões" (só com draft no site), no molde dos mapas: os mais jogados, a
 * presença nas séries com draft, os mais banidos, o primeiro ban de cada lado
 * e a taxa de vitória (com o mínimo de partidas; o espelho fica fora). Com
 * perspectiva, as vitórias e derrotas por campeão e o que ele bane e o que
 * banem contra ele. O ban vale para a série inteira: com o mapa filtrado, os
 * gráficos de ban somem (a API manda o draft zerado). Clicar numa barra
 * filtra pelo campeão; com o campeão filtrado, os anéis dele.
 */
export function ChampionsSection({ champions, scope }: Props) {
  const t = useTranslations("Statistics.champions");
  const tStats = useTranslations("Statistics");
  const list = champions.champions;
  if (list.length === 0 && champions.draft_series === 0) return null;
  const slugs = slugsByName(list);
  const filterable = {
    param: "champion" as const,
    slugs,
    categoryTitle: t("champion"),
  };

  if (scope.champion) {
    const champion = list.find((c) => c.slug === scope.champion);
    return champion ? (
      <Section title={t("title")}>
        <ChampionFocus
          champion={champion}
          draftSeries={champions.draft_series}
          matchups={champions.matchups}
          focus={scope.focus}
        />
      </Section>
    ) : null;
  }

  const draft = champions.draft_series;
  const rate = (
    title: string,
    valueTitle: string,
    count: (c: Champion) => number,
    total: (c: Champion) => number,
  ) => ({ title, valueTitle, bars: rateBars(list, valueTitle, count, total) });
  const against = champions.first_ban_sides - champions.side_first_ban_sides;
  const rankings =
    draft === 0
      ? []
      : scope.focus
        ? [
            rate(
              t("sideBanned"),
              t("banRate"),
              (c) => c.side_banned,
              () => draft,
            ),
            rate(
              t("bannedAgainst"),
              t("banRate"),
              (c) => c.banned - c.side_banned,
              () => draft,
            ),
            rate(
              t("firstBan"),
              t("firstBanValue"),
              (c) => c.side_first_bans,
              () => champions.side_first_ban_sides,
            ),
            rate(
              t("firstBanAgainst"),
              t("firstBanValue"),
              (c) => c.first_bans - c.side_first_bans,
              () => against,
            ),
          ]
        : [
            rate(
              t("presence"),
              t("presenceValue"),
              (c) => c.presence,
              () => draft,
            ),
            rate(
              t("mostBanned"),
              t("banRate"),
              (c) => c.banned,
              () => draft,
            ),
            rate(
              t("firstBan"),
              t("firstBanValue"),
              (c) => c.first_bans,
              () => champions.first_ban_sides,
            ),
          ];
  // Com um ban de cada lado por série, o primeiro ban é o ban: o gráfico
  // repetiria o dos banidos.
  const onlyBan = list.every((c) => c.first_bans === c.banned);
  const firstBans = [t("firstBan"), t("firstBanAgainst")];
  const charted = rankings.filter(
    (r) => r.bars.length > 0 && !(onlyBan && firstBans.includes(r.title)),
  );
  const played = scope.focus
    ? outcomeBars(
        list,
        { wins: tStats("wins"), losses: tStats("losses") },
        (c) => c.wins,
        (c) => c.decided,
      )
    : countBars(list, tStats("games"), (c) => c.picked);
  const decided = !scope.focus && list.some((c) => c.decided > 0);
  const winRate = rateBars(
    list,
    t("winRate"),
    (c) => c.wins,
    (c) => c.decided,
    {
      min: MIN_SAMPLE,
    },
  );

  if (played.length === 0 && charted.length === 0 && !decided) return null;
  return (
    <Section title={t("title")}>
      <ChartGrid>
        {played.length > 0 && (
          <ChartPanel title={scope.focus ? t("outcomes") : t("played")}>
            {scope.focus ? (
              <FilterChart
                chart="stacked"
                label={t("outcomes")}
                valueTitle={tStats("games")}
                tones={{
                  [tStats("wins")]: "positive",
                  [tStats("losses")]: "negative",
                }}
                bars={played}
                {...filterable}
              />
            ) : (
              <FilterChart
                chart="bar"
                label={t("played")}
                valueTitle={tStats("games")}
                bars={played}
                {...filterable}
              />
            )}
          </ChartPanel>
        )}
        {charted.map((r) => (
          <ChartPanel key={r.title} title={r.title}>
            <FilterChart
              chart="bar"
              label={r.title}
              valueTitle={r.valueTitle}
              percent
              bars={r.bars}
              {...filterable}
            />
          </ChartPanel>
        ))}
        {decided && (
          <ChartPanel
            title={t("winRate")}
            subtitle={tStats("minSample", { count: MIN_SAMPLE })}
            empty={
              winRate.length === 0
                ? tStats("noneQualify", { count: MIN_SAMPLE })
                : undefined
            }
          >
            <FilterChart
              chart="bar"
              label={t("winRate")}
              valueTitle={t("winRate")}
              percent
              bars={winRate}
              {...filterable}
            />
          </ChartPanel>
        )}
      </ChartGrid>
    </Section>
  );
}
