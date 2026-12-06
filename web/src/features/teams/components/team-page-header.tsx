import { useTranslations } from "next-intl";

import { roundName } from "@/features/matches/lib/bracket-layout";
import { usePlacement } from "@/features/members/hooks/use-placement";
import { isSingle } from "@/features/tournaments/lib/format";
import type { components } from "@/shared/api/schema";
import { ButtonLink } from "@/shared/ui/button-link";
import { PageHeader } from "@/shared/ui/page-header";
import { StatusTag } from "@/shared/ui/status-tag";
import { useTeamName } from "../hooks/use-team-name";

type Schemas = components["schemas"];

type Props = {
  tenant: string;
  slug: string;
  /** Nome já no idioma de quem vê. */
  tournamentName: string;
  page: Schemas["TeamPage"];
};

/**
 * A série da eliminação em que o time caiu: a última que ele perdeu na chave
 * (a da repescagem, na dupla). Na fase de tabela e na disputa de posições,
 * nenhuma: a colocação já diz.
 */
function eliminatedBy(page: Schemas["TeamPage"]) {
  const lost = page.series.filter((s) => {
    const r = s.match.result;
    return (
      s.format.format === "elimination" &&
      s.match.state === "completed" &&
      r?.winner != null &&
      r.winner !== s.side
    );
  });
  return lost.at(-1);
}

/**
 * O topo da página do time: a trilha (o torneio e a seção Times), o nome, a
 * etiqueta "Desistiu" (a exceção) e, no metadado, a ordem da chave e a
 * situação no torneio ("Em andamento", "3º–4º lugar, eliminado na
 * semifinal"). Antes do início, sem situação. Com alguma série, "Ver nas
 * estatísticas" leva às Estatísticas do torneio com o time no filtro, onde
 * se combinam fase, mapa e campeão.
 */
export function TeamPageHeader({ tenant, slug, tournamentName, page }: Props) {
  const t = useTranslations("Team.page");
  const name = useTeamName()(page.team);
  const place = usePlacement();
  const { team, situation, placement, stage } = page;

  const situationText = () => {
    if (!situation) return null;
    const placed = placement ? place(placement) : null;
    switch (situation) {
      case "playing":
      case "champion":
        return t(`situation.${situation}`);
      case "tie_pending":
        return placement
          ? t("situation.tie_pending", {
              place: place({ ...placement, tied: 1 }),
            })
          : null;
      case "awaiting_stage":
      case "stage_check_in_pending":
      case "substitute":
        return t(`situation.${situation}`, { stage: stage ?? 0 });
      case "eliminated": {
        if (!placed) return null;
        const by = eliminatedBy(page);
        if (!by) return t("place", { place: placed });
        const m = by.match;
        if (m.part === "losers") {
          return t("eliminatedIn.losers", { place: placed, round: m.round });
        }
        const kind = roundName(
          m.part,
          m.round,
          by.part_rounds,
          isSingle(by.format),
        ).kind;
        return kind === "semifinal" || kind === "quarterfinal"
          ? t(`eliminatedIn.${kind}`, { place: placed })
          : kind === "round"
            ? t("eliminatedIn.round", { place: placed, round: m.round })
            : t("place", { place: placed });
      }
      default:
        // Desistiu: a etiqueta diz; a colocação, quando já se definiu.
        return placed ? t("place", { place: placed }) : null;
    }
  };

  const meta = [
    team.seed != null ? t("seed", { seed: team.seed }) : null,
    situationText(),
  ]
    .filter((part) => part != null)
    .join(" · ");

  return (
    <PageHeader
      breadcrumbs={[
        { href: `/${tenant}/${slug}`, label: tournamentName },
        { href: `/${tenant}/${slug}/teams`, label: t("teams") },
      ]}
      title={name}
      tags={
        team.withdrawn && (
          <StatusTag status="cancelled">{t("withdrawn")}</StatusTag>
        )
      }
      meta={meta || undefined}
      actions={
        page.series.length > 0 && (
          <ButtonLink
            kind="tertiary"
            href={{
              pathname: `/${tenant}/${slug}/statistics`,
              query: { team: team.id },
            }}
          >
            {t("statistics.all")}
          </ButtonLink>
        )
      }
    />
  );
}
