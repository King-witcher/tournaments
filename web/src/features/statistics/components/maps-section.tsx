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
import { FilterChart } from "./filter-chart";
import { MapFocus } from "./map-focus";

type Props = {
  maps: components["schemas"]["MapsStatistics"];
  scope: StatisticsScope;
};

/**
 * "Mapas", um gráfico por pergunta, cada um ordenado pelo próprio número:
 * os mais jogados (com perspectiva, as vitórias e derrotas por mapa), o que
 * cada mapa foi no veto, os mais banidos e escolhidos, o primeiro ban de cada
 * lado (com perspectiva, o que ele escolhe e bane e o que banem contra ele),
 * "Vence quem escolhe" (com o mínimo de partidas) e os frags por partida.
 * Clicar numa barra filtra pelo mapa; com o mapa filtrado, os anéis dele.
 * Gráfico sem dado some, e a seção sem nenhum também.
 */
export function MapsSection({ maps, scope }: Props) {
  const t = useTranslations("Statistics.maps");
  const tStats = useTranslations("Statistics");
  const list = maps.maps;
  const slugs = slugsByName(list);
  const perspective = scope.focus || scope.champion !== undefined;
  const filterable = { param: "map" as const, slugs, categoryTitle: t("map") };

  if (scope.map) {
    const map = list.find((m) => m.slug === scope.map);
    return map ? (
      <Section title={t("title")}>
        <MapFocus map={map} focus={scope.focus} perspective={perspective} />
      </Section>
    ) : null;
  }

  const vetoed = list.filter((m) => m.veto_series > 0);
  const played = perspective
    ? outcomeBars(
        list,
        { wins: tStats("wins"), losses: tStats("losses") },
        (m) => m.side_wins,
        (m) => m.side_games,
      )
    : countBars(list, tStats("games"), (m) => m.played);
  const veto = scope.focus
    ? []
    : vetoed.flatMap((m) => [
        { group: t("banned"), key: m.name, value: m.banned },
        { group: t("picked"), key: m.name, value: m.picked },
        { group: t("decider"), key: m.name, value: m.deciders },
        { group: t("leftover"), key: m.name, value: m.leftover },
      ]);
  const rate = (
    title: string,
    valueTitle: string,
    count: (m: (typeof list)[number]) => number,
    total: (m: (typeof list)[number]) => number,
  ) => ({ title, valueTitle, bars: rateBars(list, valueTitle, count, total) });
  const against = maps.first_ban_sides - maps.side_first_ban_sides;
  const rankings = scope.focus
    ? [
        rate(
          t("sidePicked"),
          t("pickRate"),
          (m) => m.side_picked,
          (m) => m.veto_series,
        ),
        rate(
          t("sideBanned"),
          t("banRate"),
          (m) => m.side_banned,
          (m) => m.veto_series,
        ),
        rate(
          t("bannedAgainst"),
          t("banRate"),
          (m) => m.banned - m.side_banned,
          (m) => m.veto_series,
        ),
        rate(
          t("firstBan"),
          t("firstBanValue"),
          (m) => m.side_first_bans,
          () => maps.side_first_ban_sides,
        ),
        rate(
          t("firstBanAgainst"),
          t("firstBanValue"),
          (m) => m.first_bans - m.side_first_bans,
          () => against,
        ),
      ]
    : [
        rate(
          t("mostBanned"),
          t("banRate"),
          (m) => m.banned,
          (m) => m.veto_series,
        ),
        rate(
          t("mostPicked"),
          t("pickRate"),
          (m) => m.picked,
          (m) => m.veto_series,
        ),
        rate(
          t("firstBan"),
          t("firstBanValue"),
          (m) => m.first_bans,
          () => maps.first_ban_sides,
        ),
      ];
  // Com um ban de cada lado por série, o primeiro ban é o ban: o gráfico
  // repetiria o dos banidos.
  const onlyBan = list.every((m) => m.first_bans === m.banned);
  const firstBans = [t("firstBan"), t("firstBanAgainst")];
  const charted = rankings.filter(
    (r) => r.bars.length > 0 && !(onlyBan && firstBans.includes(r.title)),
  );
  // Com o campeão filtrado, o veto não conta: "Vence quem escolhe" some.
  const pickerSampled = !perspective && list.some((m) => m.picker_games > 0);
  const pickerWins = rateBars(
    list,
    t("pickerWins"),
    (m) => m.picker_wins,
    (m) => m.picker_games,
    { min: MIN_SAMPLE },
  );
  const frags = perspective
    ? []
    : list
        .filter((m) => m.scored > 0)
        .map((m) => ({
          group: t("frags"),
          key: m.name,
          value: Math.round((m.frags / m.scored) * 10) / 10,
        }))
        .sort((a, b) => b.value - a.value);

  if (
    played.length === 0 &&
    veto.length === 0 &&
    charted.length === 0 &&
    !pickerSampled &&
    frags.length === 0
  ) {
    return null;
  }
  return (
    <Section title={t("title")}>
      <ChartGrid>
        {played.length > 0 && (
          <ChartPanel title={perspective ? t("outcomes") : t("played")}>
            {perspective ? (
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
        {veto.length > 0 && (
          <ChartPanel title={t("veto")}>
            <FilterChart
              chart="stacked"
              label={t("veto")}
              valueTitle={t("vetoValue")}
              percent
              tones={{
                [t("banned")]: "negative",
                [t("picked")]: "positive",
                [t("decider")]: "positive-secondary",
                [t("leftover")]: "neutral",
              }}
              bars={veto}
              {...filterable}
            />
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
        {pickerSampled && (
          <ChartPanel
            title={t("pickerWins")}
            subtitle={tStats("minSample", { count: MIN_SAMPLE })}
            empty={
              pickerWins.length === 0
                ? tStats("noneQualify", { count: MIN_SAMPLE })
                : undefined
            }
          >
            <FilterChart
              chart="bar"
              label={t("pickerWins")}
              valueTitle={t("pickerWins")}
              percent
              bars={pickerWins}
              {...filterable}
            />
          </ChartPanel>
        )}
        {frags.length > 0 && (
          <ChartPanel title={t("frags")}>
            <FilterChart
              chart="bar"
              label={t("frags")}
              valueTitle={t("frags")}
              bars={frags}
              {...filterable}
            />
          </ChartPanel>
        )}
      </ChartGrid>
    </Section>
  );
}
