import { useLocale, useTranslations } from "next-intl";

import { teamName } from "@/features/teams/lib/team-name";
import { localizedName } from "@/features/tournaments/lib/localize";
import type { components } from "@/shared/api/schema";
import { LinkTile } from "@/shared/ui/link-tile";
import { MetaLines } from "@/shared/ui/meta-lines";
import { Section } from "@/shared/ui/section";
import { TileGrid } from "@/shared/ui/tile-grid";
import type { StatisticsScope } from "../lib/scope";

type Highlights = components["schemas"]["Highlights"];
type Highlight = components["schemas"]["Highlight"];
type Kind = keyof Highlights;

type Props = {
  highlights: Highlights;
  scope: StatisticsScope;
};

/** A ordem dos cartões e o que o valor de cada um diz. */
const KINDS: {
  kind: Kind;
  value: "margin" | "frags" | "rating" | "deficit";
}[] = [
  { kind: "biggest_win", value: "margin" },
  { kind: "biggest_loss", value: "margin" },
  { kind: "closest", value: "margin" },
  { kind: "most_frags", value: "frags" },
  { kind: "upset", value: "rating" },
  { kind: "comeback", value: "deficit" },
];

const TITLES = {
  biggest_win: "biggestWin",
  biggest_loss: "biggestLoss",
  closest: "closest",
  most_frags: "mostFrags",
  upset: "upset",
  comeback: "comeback",
} as const;

/**
 * "Destaques": um cartão por recorde (maior goleada, mapa mais disputado,
 * mais frags num mapa, maior zebra, maior virada; com um jogador, time ou
 * campeão em perspectiva, a maior vitória e a maior derrota dele), cada um levando à
 * série. Os de mapa dizem a partida e o mapa; os de série, o placar em
 * partidas. Sem nenhum, a seção some.
 */
export function HighlightsSection({ highlights, scope }: Props) {
  const t = useTranslations("Statistics.highlights");
  const tTeam = useTranslations("Team");
  const tMember = useTranslations("Member");
  const locale = useLocale();
  const shown = KINDS.flatMap(({ kind, value }) => {
    const h = highlights[kind];
    return h ? [{ kind, value, h }] : [];
  });
  if (shown.length === 0) return null;
  const name = (side: Highlight["a"]) =>
    teamName(side.team, {
      deleted: tMember("deletedAccount"),
      teamOf: (captain) => tTeam("teamOf", { captain }),
    });
  const title = (kind: Kind) =>
    kind === "biggest_win" && (scope.focus || scope.champion !== undefined)
      ? t("biggestWinFocus")
      : t(TITLES[kind]);

  return (
    <Section title={t("title")}>
      <TileGrid>
        {shown.map(({ kind, value, h }) => (
          <LinkTile
            key={kind}
            href={`/${scope.tenant}/${h.tournament.slug}/matches/${h.match}`}
            title={title(kind)}
            meta={
              <MetaLines
                lines={[
                  t("score", {
                    a: name(h.a),
                    scoreA: h.a.score ?? 0,
                    scoreB: h.b.score ?? 0,
                    b: name(h.b),
                  }),
                  t(value, { value: h.value }),
                  h.game != null && h.map
                    ? t("game", { number: h.game, map: h.map.name })
                    : null,
                  scope.showTournament
                    ? localizedName(h.tournament, locale)
                    : null,
                ]}
              />
            }
          />
        ))}
      </TileGrid>
    </Section>
  );
}
