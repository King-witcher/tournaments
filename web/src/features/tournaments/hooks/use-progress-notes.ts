import { useTranslations } from "next-intl";

import type { components } from "@/shared/api/schema";

type Schemas = components["schemas"];

/**
 * A linha curta embaixo dos passos do ciclo do torneio: em andamento,
 * quantas séries da fase atual já se decidiram. Encerrado, nenhuma: quem
 * venceu está no topo da Visão geral (`TournamentWinner`), e repetir o nome
 * aqui o faria aparecer duas vezes. Sem a chave (antes do início, ou a API
 * falhou), nenhuma.
 */
export function useProgressNotes() {
  const t = useTranslations("Tournament.overview");
  return (
    tournament: Schemas["Tournament"],
    bracket: Schemas["TournamentBracket"] | undefined,
  ): Partial<Record<Schemas["TournamentStatus"], string>> => {
    if (!bracket || tournament.status !== "in_progress") return {};
    // Bye e o reset que não precisou não se jogam.
    const played = bracket.matches.filter(
      (m) => m.state !== "bye" && m.state !== "not_needed",
    );
    const counts = {
      done: played.filter((m) => m.state === "completed").length,
      total: played.length,
    };
    return {
      in_progress:
        tournament.stages.length > 1
          ? t("decidedStage", { stage: bracket.stage, ...counts })
          : t("decided", counts),
    };
  };
}
