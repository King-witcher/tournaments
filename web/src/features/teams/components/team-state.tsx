import { useTranslations } from "next-intl";

import type { components } from "@/shared/api/schema";
import { IconIndicator } from "@/shared/ui/icon-indicator";
import { StatusTag } from "@/shared/ui/status-tag";
import { type Formation, teamState } from "../lib/formation";
import { teamLeft } from "../lib/team-name";

type Props = {
  team: components["schemas"]["Team"];
  formation: Formation;
  /** O check-in conta para o time estar completo (`checkInShown`). */
  checkIn: boolean;
  /** Já começou: o check-in deixa de importar; desistência, saída e desfalque. */
  started: boolean;
  /** Em andamento: o desfalque importa (encerrado, não mais). */
  inProgress?: boolean;
};

/**
 * O estado do time no cabeçalho dele, só quando há o que dizer: antes de
 * iniciar, o que falta (indicador de atenção do Carbon, não vermelho: é
 * trabalho em andamento); depois, o time da chave desfalcado (o mesmo
 * indicador, com quantos jogadores faltam na comunidade); desistência e saída
 * (etiqueta, na cor de cancelado). O time completo não leva nada: é o caso
 * esperado.
 */
export function TeamState({
  team,
  formation,
  checkIn,
  started,
  inProgress,
}: Props) {
  const t = useTranslations("Team.state");
  if (team.withdrawn) {
    return (
      <StatusTag status="cancelled" size="sm">
        {t("withdrawn")}
      </StatusTag>
    );
  }
  if (teamLeft(team)) {
    return (
      <StatusTag status="cancelled" size="sm">
        {t("out")}
      </StatusTag>
    );
  }
  if (started) {
    // Desfalcado: na chave, joga com menos (quem saiu do time ou da
    // comunidade), sem W.O.
    const active = team.members.filter((m) => !m.left).length;
    const short = formation.team_size - active;
    if (!inProgress || team.seed == null || short <= 0) return null;
    return (
      <IconIndicator
        kind="caution-minor"
        label={t("missing", { count: short })}
      />
    );
  }
  switch (teamState(team, formation, checkIn)) {
    case "complete":
      return null;
    case "missing":
      return (
        <IconIndicator
          kind="caution-minor"
          label={t("missing", {
            count: formation.team_size - team.members.length,
          })}
        />
      );
    case "checkInPending":
      return <IconIndicator kind="caution-minor" label={t("checkInPending")} />;
  }
}
