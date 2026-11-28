import { getLocale, getTranslations } from "next-intl/server";
import { Suspense } from "react";

import { getCurrentUser } from "@/features/auth/server";
import { LiveMatches } from "@/features/matches/components/live-matches";
import { OpenSeries } from "@/features/matches/components/open-series";
import { PendingMatches } from "@/features/matches/components/pending-matches";
import { PendingTiesTask } from "@/features/matches/components/pending-ties-task";
import { StandingsPreview } from "@/features/matches/components/standings-preview";
import { TournamentWinner } from "@/features/matches/components/tournament-winner";
import { OPEN_TIES_QUERY } from "@/features/matches/lib/ties";
import { loadBracket } from "@/features/matches/server";
import { MyParticipation } from "@/features/participants/components/my-participation";
import { NextStage } from "@/features/stages/components/next-stage";
import {
  isLastStage,
  pendingStage,
  withStageStatus,
} from "@/features/stages/lib/stages";
import { PageColumns } from "@/shared/ui/page-columns";
import { Panel } from "@/shared/ui/panel";
import { Section } from "@/shared/ui/section";
import { SectionSkeleton } from "@/shared/ui/skeleton";
import { UserText } from "@/shared/ui/user-text";
import { localizedTexts } from "../lib/localize";
import { hasStarted } from "../lib/status";
import { loadTournament } from "../server";
import { TournamentSetupSummary } from "./tournament-setup-summary";
import { TournamentStateSection } from "./tournament-state-section";

type Props = { tenant: string; slug: string };

/**
 * A Visão geral, o painel do torneio, em duas colunas a partir do `lg`. Na
 * principal, do que pede ação de quem vê ao que só informa; o que informa
 * muda com o momento do torneio:
 * - antes de começar, a descrição e o resumo do formato (com o link para as
 *   regras): é o que decide entrar;
 * - em andamento, os avisos dos empates a decidir (organização) e das séries
 *   que esperam quem vê, "Sua situação", a fase seguinte à espera e o jogo:
 *   no round robin e no suíço, o topo da classificação e as séries em
 *   andamento; na eliminação e na disputa de posições, as séries a jogar;
 * - encerrado, quem venceu no topo, com o 2º e o 3º, e "Sua situação".
 * Depois do início, a descrição e o formato ficam na seção Regras, com o
 * link no estado do torneio: quem joga já os conhece.
 * Na estreita, o estado do torneio: o ciclo, um passo embaixo do outro, com
 * o andamento das séries ou quem venceu. O erro e o login já aparecem na
 * casca; aqui, nada. Fica em `<Suspense>`.
 */
export async function TournamentOverview({ tenant, slug }: Props) {
  const [t, locale, loaded] = await Promise.all([
    getTranslations("Tournament"),
    getLocale(),
    loadTournament(tenant, slug),
  ]);
  if (loaded.kind !== "ok") return null;

  const { me, tournament } = loaded;
  const organizer = me.role !== "player";
  const started = hasStarted(tournament.status);
  // A chave da fase atual: as pendências, o andamento e quem venceu (a mesma
  // busca da seção Chave).
  const loadedBracket = started ? await loadBracket(tenant, slug) : undefined;
  const bracket =
    loadedBracket?.kind === "ok"
      ? withStageStatus(tournament, loadedBracket.data)
      : undefined;
  const base = `/${tenant}/${slug}`;
  const matchesPath = `${base}/matches`;
  const { description } = localizedTexts(tournament, locale);
  const playing = bracket?.status === "in_progress";
  const table =
    bracket?.format.format === "round_robin" ||
    bracket?.format.format === "swiss";
  // O time de quem vê, para a linha dele no topo da classificação (a sessão já
  // foi buscada pela casca: `cache`).
  const user =
    playing && table && tournament.registered
      ? await getCurrentUser()
      : undefined;
  const myTeam = user
    ? bracket?.entrants.find((e) =>
        e.members.some((m) => m.user_id === user.id),
      )?.id
    : undefined;

  return (
    <PageColumns
      main={
        <>
          {bracket?.status === "finished" && (
            <Panel>
              <TournamentWinner
                tenant={tenant}
                tournament={slug}
                bracket={bracket}
                standingsHref={`${base}/standings`}
              />
            </Panel>
          )}
          {organizer && bracket && bracket.pending_ties.length > 0 && (
            <PendingTiesTask
              href={`${base}/standings?${OPEN_TIES_QUERY}`}
              stage={bracket.stage}
              lastStage={isLastStage(tournament, bracket.stage)}
            />
          )}
          {bracket && (
            <PendingMatches bracket={bracket} basePath={matchesPath} />
          )}
          <MyParticipation
            tenant={tenant}
            tournament={tournament}
            organizer={organizer}
          />
          {pendingStage(tournament) && (
            <Suspense fallback={<SectionSkeleton rows={2} />}>
              <NextStage
                tenant={tenant}
                tournament={tournament}
                organizer={organizer}
              />
            </Suspense>
          )}
          {playing && table && (
            <>
              <StandingsPreview
                bracket={bracket}
                myTeam={myTeam}
                standingsHref={`${base}/standings`}
              />
              <LiveMatches bracket={bracket} basePath={matchesPath} />
            </>
          )}
          {playing && !table && (
            <OpenSeries
              tenant={tenant}
              tournament={slug}
              bracket={bracket}
              bracketHref={`${base}/bracket`}
            />
          )}
          {!started && description && (
            <Panel>
              <Section title={t("description")}>
                <UserText>{description}</UserText>
              </Section>
            </Panel>
          )}
          {!started && (
            <Panel>
              <TournamentSetupSummary
                tournament={tournament}
                rulesHref={`${base}/rules`}
              />
            </Panel>
          )}
        </>
      }
      aside={
        <Panel>
          <TournamentStateSection
            tenant={tenant}
            tournament={tournament}
            bracket={bracket}
            organizer={organizer}
            rulesHref={started ? `${base}/rules` : undefined}
          />
        </Panel>
      }
    />
  );
}
