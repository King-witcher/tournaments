import { useLocale, useTranslations } from "next-intl";

import type { components } from "@/shared/api/schema";
import { Stack } from "@/shared/ui/carbon/stack";
import { ChartPanel } from "@/shared/ui/chart-panel";
import { NumberTile, NumberTiles } from "@/shared/ui/number-tile";
import { RateRing, RateRings } from "@/shared/ui/rate-ring";

type Map = components["schemas"]["MapStatistics"];

type Props = {
  map: Map;
  /** Um jogador ou time em perspectiva: as taxas são as do lado dele. */
  focus: boolean;
  /** Com perspectiva (jogador, time ou campeão), a taxa de vitória do lado dela. */
  perspective: boolean;
};

type Ring = {
  label: string;
  count: number;
  total: number;
  unit: "series" | "games";
};

/**
 * O mapa filtrado em anéis, cada um com a amostra: a taxa de ban, de escolha
 * e de decisivo nas séries com ele no pool e "Vence quem escolhe" (com
 * perspectiva, a vitória do lado dela e o que ele escolhe e bane e o que
 * banem contra ele), e os frags por partida embaixo. Anel sem amostra some
 * (com o campeão filtrado, o veto não conta).
 */
export function MapFocus({ map: m, focus, perspective }: Props) {
  const t = useTranslations("Statistics.maps");
  const tStats = useTranslations("Statistics");
  const locale = useLocale();
  const average = (sum: number, of: number) =>
    (Math.round((sum / of) * 10) / 10).toLocaleString(locale);

  const rings: Ring[] = [
    ...(perspective
      ? [
          {
            label: tStats("wins"),
            count: m.side_wins,
            total: m.side_games,
            unit: "games" as const,
          },
        ]
      : []),
    ...(focus
      ? [
          {
            label: t("pickRate"),
            count: m.side_picked,
            total: m.veto_series,
            unit: "series" as const,
          },
          {
            label: t("banRate"),
            count: m.side_banned,
            total: m.veto_series,
            unit: "series" as const,
          },
          {
            label: t("bannedAgainstRate"),
            count: m.banned - m.side_banned,
            total: m.veto_series,
            unit: "series" as const,
          },
        ]
      : [
          {
            label: t("banRate"),
            count: m.banned,
            total: m.veto_series,
            unit: "series" as const,
          },
          {
            label: t("pickRate"),
            count: m.picked,
            total: m.veto_series,
            unit: "series" as const,
          },
          {
            label: t("deciderRate"),
            count: m.deciders,
            total: m.veto_series,
            unit: "series" as const,
          },
          {
            label: t("pickerWins"),
            count: m.picker_wins,
            total: m.picker_games,
            unit: "games" as const,
          },
        ]),
  ].filter((r) => r.total > 0);
  const scored = perspective ? m.side_scored : m.scored;
  const games = perspective ? m.side_games : m.played;

  return (
    <ChartPanel title={m.name}>
      <Stack gap={6}>
        {rings.length > 0 && (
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
        )}
        <NumberTiles label={m.name}>
          <NumberTile
            label={tStats("games")}
            value={games.toLocaleString(locale)}
          />
          {scored > 0 && (
            <NumberTile
              label={t("frags")}
              value={average(perspective ? m.side_frags : m.frags, scored)}
            />
          )}
          {scored > 0 && (
            <NumberTile
              label={perspective ? t("fragsAgainst") : t("margin")}
              value={average(
                perspective ? m.side_frags_against : m.margin,
                scored,
              )}
            />
          )}
        </NumberTiles>
      </Stack>
    </ChartPanel>
  );
}
