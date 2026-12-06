import { useLocale, useTranslations } from "next-intl";

import type { components } from "@/shared/api/schema";
import { LocalDateTime } from "@/shared/ui/local-date-time";
import { PageHeader } from "@/shared/ui/page-header";
import { StatusTag } from "@/shared/ui/status-tag";
import { useModeLabel } from "../hooks/use-mode-label";
import { usePlayerCount } from "../hooks/use-player-count";
import { TOURNAMENT_TITLE_ID } from "../lib/focus";
import { formatKind } from "../lib/format";
import { localizedName } from "../lib/localize";
import { hasStarted, participantsEditable } from "../lib/status";
import { TournamentActions } from "./tournament-actions";
import { TournamentOverflow } from "./tournament-overflow";

type Schemas = components["schemas"];

type Props = {
  tenant: string;
  /** A comunidade, com o papel de quem vê. */
  me: Schemas["MyTenant"];
  tournament: Schemas["Tournament"];
  /** Referência para saber se a data de início já passou. */
  now: Date;
};

/**
 * O topo da página do torneio: "Torneio" acima do título (a linha das
 * outras seções, sem o nome, que é o título), o nome no idioma de quem vê, a
 * etiqueta "Rascunho" (os outros estados ficam no menu lateral e no ciclo), a linha modalidade · formato · melhor de · início · inscritos
 * (· "Só por link") e as ações de quem vê, com o raro e o destrutivo no ⋯.
 */
export function TournamentHeader({ tenant, me, tournament, now }: Props) {
  const t = useTranslations("Tournament");
  const tStatus = useTranslations("TournamentStatus");
  const tAdmission = useTranslations("Admission");
  const locale = useLocale();
  const modeLabel = useModeLabel();
  const playerCount = usePlayerCount();
  const organizer = me.role !== "player";
  const [stage] = tournament.stages;
  const kind = formatKind(stage);
  const several = tournament.stages.length > 1;
  const startsAt = tournament.starts_at;
  // Data que já passou (começou, ou a organização ainda não iniciou): "início
  // marcado para", não "começa", que daria a entender que ainda vai começar.
  const past =
    hasStarted(tournament.status) ||
    (startsAt != null && new Date(startsAt) <= now);

  return (
    <PageHeader
      context={{ kind: t("kind") }}
      image={tournament.cover_url}
      // tabIndex -1: recebe o foco depois de publicar, iniciar, desfazer…,
      // quando o botão usado some no refresh.
      title={
        <span id={TOURNAMENT_TITLE_ID} tabIndex={-1}>
          {localizedName(tournament, locale)}
        </span>
      }
      // O estado está no menu lateral e no ciclo da mesma página: a etiqueta
      // fica só no rascunho, que ainda não é público.
      tags={
        tournament.status === "draft" && (
          <StatusTag status="neutral">{tStatus("draft")}</StatusTag>
        )
      }
      meta={
        <>
          {modeLabel(tournament.mode, tournament.team_size)}
          {" · "}
          {several
            ? tournament.stages
                .map((s) => t(`setup.bracket.${formatKind(s)}`))
                .join(" → ")
            : t(`setup.bracket.${kind}`)}
          {!several && (
            <>
              {" · "}
              {t("meta.bestOf", { bestOf: stage.best_of })}
            </>
          )}
          {" · "}
          {startsAt
            ? t.rich(past ? "startedAt" : "startsAt", {
                date: () => <LocalDateTime value={startsAt} />,
              })
            : t("noStartDate")}
          {" · "}
          {playerCount(tournament) ??
            t("meta.participants", {
              count: tournament.participants,
              max: tournament.max_participants,
            })}
          {tournament.admission === "invite_only" &&
            participantsEditable(tournament.status) && (
              <>
                {" · "}
                {tAdmission("inviteOnly")}
              </>
            )}
        </>
      }
      actions={
        <TournamentActions
          tenant={tenant}
          tournament={tournament}
          organizer={organizer}
        />
      }
      overflow={
        <TournamentOverflow
          tenant={tenant}
          tournament={tournament}
          organizer={organizer}
          owner={me.role === "owner"}
        />
      }
    />
  );
}
