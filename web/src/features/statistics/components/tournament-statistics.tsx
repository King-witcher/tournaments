import { getTranslations } from "next-intl/server";

import { PendingContent } from "@/features/members/components/pending-content";
import { SearchTransition } from "@/features/members/components/search-transition";
import { StageTabs } from "@/features/stages/components/stage-tabs";
import { loadTournament } from "@/features/tournaments/server";
import { apiErrorMessage } from "@/shared/api/errors";
import { Stack } from "@/shared/ui/carbon/stack";
import { FormRow } from "@/shared/ui/form-row";
import { Notice } from "@/shared/ui/notice";
import { Section } from "@/shared/ui/section";
import { getTournamentStatistics } from "../server";
import { FocusStatistics } from "./focus-statistics";
import { StatisticsSkeleton } from "./statistics-skeleton";
import { StatisticsView } from "./statistics-view";
import { TeamSelect } from "./team-select";

type Props = {
  tenant: string;
  slug: string;
  /** A fase do endereço; sem ela, o torneio inteiro. */
  stage: number | undefined;
  /** O time do endereço. */
  team: number | undefined;
};

/**
 * As estatísticas do torneio, ao vivo e iguais para todos: com mais de uma
 * fase jogada, as abas (Todas e cada fase, como na Chave); o resumo, os
 * mapas e os campeões; e "Por jogador" (ou "Por time"), com a escolha de um
 * e os mapas e campeões dele, para estudar o adversário. Fica em `<Suspense>`.
 */
export async function TournamentStatistics({
  tenant,
  slug,
  stage,
  team,
}: Props) {
  const [loaded, found, t, tStages] = await Promise.all([
    getTournamentStatistics(tenant, slug, stage, team),
    loadTournament(tenant, slug),
    getTranslations("Statistics"),
    getTranslations("Stages"),
  ]);
  if (!loaded.ok) {
    return <Notice kind="error">{await apiErrorMessage(loaded.code)}</Notice>;
  }
  const s = loaded.data;
  const duel = found.kind !== "ok" || found.tournament.mode === "duel";
  const base = `/${tenant}/${slug}/statistics`;

  const content = (
    <SearchTransition>
      <Stack gap={7}>
        <StatisticsView statistics={s.statistics} />
        {s.teams.length > 0 && (
          <Section title={duel ? t("focus.player") : t("focus.team")}>
            <Stack gap={6}>
              {/* Um campo curto sozinho: no FormRow, para não esticar. */}
              <FormRow columns={4}>
                <TeamSelect
                  base={base}
                  stage={stage}
                  teams={s.teams}
                  value={s.team ? team : undefined}
                  duel={duel}
                />
              </FormRow>
              {/* Só o detalhe espera a troca de time; o resto não muda. */}
              <PendingContent
                label={t("loading")}
                fallback={<StatisticsSkeleton focus />}
              >
                {s.team && <FocusStatistics statistics={s.team} />}
              </PendingContent>
            </Stack>
          </Section>
        )}
      </Stack>
    </SearchTransition>
  );

  if (s.stages.length < 2) return content;
  return (
    <StageTabs
      label={t("stages")}
      options={[
        { value: "all", text: t("allStages") },
        ...s.stages.map((n) => ({
          value: String(n),
          text: tStages("stageOption", { number: n }),
        })),
      ]}
      value={stage === undefined ? "all" : String(stage)}
    >
      {content}
    </StageTabs>
  );
}
