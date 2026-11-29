import { useTranslations } from "next-intl";

import { shownNickname } from "@/features/members/lib/nickname";
import type { components } from "@/shared/api/schema";
import { BarChart } from "@/shared/ui/bar-chart";
import { ChartGrid } from "@/shared/ui/chart-grid";
import { ChartPanel } from "@/shared/ui/chart-panel";
import { Section } from "@/shared/ui/section";
import { countBars, MIN_SAMPLE, rateBars, TOP_PLAYERS } from "../lib/bars";

type Props = {
  players: components["schemas"]["PlayerStatistics"][];
  duel: boolean;
  /** Com o campeão filtrado, "Mais campeões diferentes" não diz nada (todos jogaram um). */
  championFiltered: boolean;
};

/**
 * "Jogadores": os líderes, os 10 primeiros de cada gráfico, nos outros
 * filtros (os melhores no mapa, quem mais joga o campeão): a taxa de vitória
 * (com o mínimo de partidas), as partidas, no duelo o saldo de frags e os
 * frags por partida (no TDM o placar é do time) e os campeões diferentes.
 * Com um jogador ou time em perspectiva, a API manda vazio e a seção some.
 */
export function PlayersSection({ players, duel, championFiltered }: Props) {
  const t = useTranslations("Statistics.players");
  const tStats = useTranslations("Statistics");
  const tMember = useTranslations("Member");
  if (players.length === 0) return null;
  const named = players.map((p) => ({
    ...p,
    name: shownNickname(p.player.nickname, tMember("deletedAccount")),
  }));
  const decided = named.some((p) => p.decided > 0);
  const winRate = rateBars(
    named,
    t("winRate"),
    (p) => p.wins,
    (p) => p.decided,
    {
      min: MIN_SAMPLE,
      limit: TOP_PLAYERS,
    },
  );
  const games = countBars(named, tStats("games"), (p) => p.games, TOP_PLAYERS);
  const scored = duel ? named.filter((p) => p.scored > 0) : [];
  const fragDiff = scored
    .map((p) => ({
      group: t("fragDiffValue"),
      key: p.name,
      value: p.frags - p.frags_against,
    }))
    .sort((a, b) => b.value - a.value || a.key.localeCompare(b.key))
    .slice(0, TOP_PLAYERS);
  const perGame = scored
    .filter((p) => p.scored >= MIN_SAMPLE)
    .map((p) => ({
      group: t("fragsPerGame"),
      key: p.name,
      value: Math.round((p.frags / p.scored) * 10) / 10,
    }))
    .sort((a, b) => b.value - a.value || a.key.localeCompare(b.key))
    .slice(0, TOP_PLAYERS);
  const versatility = championFiltered
    ? []
    : countBars(named, t("championsValue"), (p) => p.champions, TOP_PLAYERS);
  const category = { categoryTitle: t("player") };

  return (
    <Section title={t("title")}>
      <ChartGrid>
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
            <BarChart
              label={t("winRate")}
              valueTitle={t("winRate")}
              percent
              bars={winRate}
              {...category}
            />
          </ChartPanel>
        )}
        {games.length > 0 && (
          <ChartPanel title={t("mostGames")}>
            <BarChart
              label={t("mostGames")}
              valueTitle={tStats("games")}
              bars={games}
              {...category}
            />
          </ChartPanel>
        )}
        {fragDiff.length > 0 && (
          <ChartPanel title={t("fragDiff")}>
            <BarChart
              label={t("fragDiff")}
              valueTitle={t("fragDiffValue")}
              bars={fragDiff}
              {...category}
            />
          </ChartPanel>
        )}
        {scored.length > 0 && (
          <ChartPanel
            title={t("fragsPerGame")}
            subtitle={tStats("minSample", { count: MIN_SAMPLE })}
            empty={
              perGame.length === 0
                ? tStats("noneQualify", { count: MIN_SAMPLE })
                : undefined
            }
          >
            <BarChart
              label={t("fragsPerGame")}
              valueTitle={t("fragsPerGame")}
              bars={perGame}
              {...category}
            />
          </ChartPanel>
        )}
        {versatility.length > 0 && (
          <ChartPanel title={t("versatility")}>
            <BarChart
              label={t("versatility")}
              valueTitle={t("championsValue")}
              bars={versatility}
              {...category}
            />
          </ChartPanel>
        )}
      </ChartGrid>
    </Section>
  );
}
