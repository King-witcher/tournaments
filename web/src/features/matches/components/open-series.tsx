import { useTranslations } from "next-intl";

import { isSingle } from "@/features/tournaments/lib/format";
import type { components } from "@/shared/api/schema";
import { Stack } from "@/shared/ui/carbon/stack";
import { Link } from "@/shared/ui/link";
import { Section } from "@/shared/ui/section";
import { useMatchLabels } from "../hooks/use-match-labels";
import { MatchCard } from "./match-card";
import styles from "./rounds-list.module.scss";

type Schemas = components["schemas"];
type Match = Schemas["BracketMatch"];

const PART_ORDER: Schemas["BracketPart"][] = [
  "winners",
  "losers",
  "grand_final",
  "placement",
];

type Props = {
  tenant: string;
  /** Slug do torneio. */
  tournament: string;
  bracket: Schemas["TournamentBracket"];
  /** A seção Chave, com a chave inteira. */
  bracketHref: string;
};

/**
 * Na Visão geral, com a eliminação ou a disputa de posições em andamento, o
 * que a classificação seria numa tabela: as séries que já têm os dois lados e
 * ainda não se decidiram (prontas ou sendo jogadas), com os cartões da chave,
 * agrupadas pela rodada ("Semifinal"; na dupla, com a parte: "Repescagem ·
 * Rodada 2"). Toma o lugar de "Séries em andamento", que repetiria os mesmos
 * cartões. Some sem nenhuma (a próxima rodada espera a anterior).
 */
export function OpenSeries({
  tenant,
  tournament,
  bracket,
  bracketHref,
}: Props) {
  const t = useTranslations("Bracket");
  const tOverview = useTranslations("Tournament.overview");
  const single = isSingle(bracket.format);
  const { roundTitle } = useMatchLabels(single);
  const entrants = new Map(bracket.entrants.map((e) => [e.id, e]));

  const lastRound = new Map<Schemas["BracketPart"], number>();
  for (const m of bracket.matches) {
    lastRound.set(m.part, Math.max(lastRound.get(m.part) ?? 0, m.round));
  }
  const open = bracket.matches.filter(
    (m) =>
      m.state !== "completed" &&
      m.state !== "bye" &&
      m.state !== "not_needed" &&
      m.a.team_id != null &&
      m.b.team_id != null,
  );
  if (open.length === 0) return null;

  const groups = new Map<string, Match[]>();
  for (const m of [...open].sort(
    (a, b) =>
      PART_ORDER.indexOf(a.part) - PART_ORDER.indexOf(b.part) ||
      a.round - b.round ||
      a.index - b.index,
  )) {
    const key = `${m.part}-${m.round}`;
    groups.set(key, [...(groups.get(key) ?? []), m]);
  }
  // Na dupla, a parte diz de qual chave é a rodada; a grande final já se diz.
  const title = ([m]: Match[]) => {
    if (m.part === "placement") return t("parts.placement");
    const round = roundTitle(m.part, m.round, lastRound.get(m.part) ?? m.round);
    return single || m.part === "grand_final"
      ? round
      : tOverview("partRound", { part: t(`parts.${m.part}`), round });
  };

  return (
    <Section
      title={tOverview("openSeries")}
      action={<Link href={bracketHref}>{tOverview("seeBracket")}</Link>}
    >
      <Stack gap={6}>
        {[...groups.entries()].map(([key, matches]) => (
          <section key={key} className={styles.round}>
            <h3 className={styles.title}>{title(matches)}</h3>
            <ol className={styles.matches}>
              {matches.map((m) => (
                <li key={m.key}>
                  <MatchCard
                    tenant={tenant}
                    match={m}
                    single={single}
                    entrants={entrants}
                    tournament={tournament}
                    href={`/${tenant}/${tournament}/matches/${m.key}`}
                  />
                </li>
              ))}
            </ol>
          </section>
        ))}
      </Stack>
    </Section>
  );
}
