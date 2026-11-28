import { useLocale, useTranslations } from "next-intl";

import type { components } from "@/shared/api/schema";
import { NumberTile, NumberTiles } from "@/shared/ui/number-tile";
import { usePercent } from "../hooks/use-rate";

type Props = {
  summary: components["schemas"]["Summary"];
};

/**
 * O resumo no topo das estatísticas, em números grandes: séries (com o placar
 * mais comum), partidas (com os W.O.), as séries que foram à última partida
 * e as viradas. Os dois últimos só com série de 3 partidas ou mais.
 */
export function StatisticsSummary({ summary: s }: Props) {
  const t = useTranslations("Statistics.summary");
  const locale = useLocale();
  const percent = usePercent();
  const number = (n: number) => n.toLocaleString(locale);
  const common = s.scores[0];
  return (
    <NumberTiles label={t("label")}>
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
      {s.full_length.of > 0 && (
        <NumberTile
          label={t("fullLength")}
          value={percent(s.full_length.count, s.full_length.of)}
          detail={t("ofSeries", s.full_length)}
        />
      )}
      {s.comebacks.of > 0 && (
        <NumberTile
          label={t("comebacks")}
          value={percent(s.comebacks.count, s.comebacks.of)}
          detail={t("comebacksDetail", s.comebacks)}
        />
      )}
    </NumberTiles>
  );
}
