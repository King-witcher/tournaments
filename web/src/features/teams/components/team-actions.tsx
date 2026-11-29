"use client";

import { useTranslations } from "next-intl";
import { useState } from "react";

import { useRouter } from "@/i18n/navigation";
import { api } from "@/shared/api/client";
import type { components } from "@/shared/api/schema";
import { useApiAction } from "@/shared/api/use-api-action";
import { useMenuTrigger } from "@/shared/hooks/use-menu-trigger";
import { focusIfLost } from "@/shared/lib/focus";
import { ActionWithNote } from "@/shared/ui/action-with-note";
import {
  type OverflowAction,
  OverflowActions,
} from "@/shared/ui/overflow-actions";
import { useTeamName } from "../hooks/use-team-name";
import { teamBlockId } from "../lib/focus";
import type { Formation } from "../lib/formation";
import { CaptainModal } from "./captain-modal";
import { MergeTeamsModal } from "./merge-teams-modal";
import { RenameTeamModal } from "./rename-team-modal";

type Props = {
  tenant: string;
  tournament: string;
  team: components["schemas"]["Team"];
  /** Renomear e trocar o capitão: até o torneio encerrar. */
  editable: boolean;
  /** Marcar desistência: em andamento, time da chave que não desistiu. */
  inPlay: boolean;
  /** A formação, para juntar com outro time (o tamanho e os outros times). */
  formation: Formation;
};

type Dialog = "rename" | "captain" | "merge";

/**
 * O ⋯ de um time na seção Times, para a organização: renomear, trocar o
 * capitão (menos no desistido, que guarda o de quando desistiu), juntar com
 * outro time (em andamento, no time com vaga, se há outro time da chave sem
 * desistência) e marcar a desistência do time (com a pergunta). Substituir e
 * tirar do time ficam no ⋯ de cada jogador (`PlayerActions`). Depois, a
 * página recarrega e o foco volta ao menu (ou ao bloco do time, se o menu
 * sumiu).
 */
export function TeamActions({
  tenant,
  tournament,
  team,
  editable,
  inPlay,
  formation,
}: Props) {
  const t = useTranslations("Team");
  const name = useTeamName()(team);
  const router = useRouter();
  const { wrapper, trigger } = useMenuTrigger();
  const [dialog, setDialog] = useState<Dialog>();
  const withdraw = useApiAction();

  const done = () => {
    setDialog(undefined);
    router.refresh();
    requestAnimationFrame(() => trigger.current?.focus());
    focusIfLost(teamBlockId(team.id));
  };
  const close = () => setDialog(undefined);
  const params = { path: { slug: tenant, tournament, team: team.id } };

  const items: OverflowAction[] = [];
  if (editable) {
    items.push({
      label: t("rename.open"),
      onSelect: () => setDialog("rename"),
    });
    // O capitão do desistido dá o nome do time sem nome, que não muda mais.
    if (!team.withdrawn && team.members.filter((m) => !m.left).length > 1) {
      items.push({
        label: t("captain.open"),
        onSelect: () => setDialog("captain"),
      });
    }
  }
  // Juntar: as vagas deste time e os outros da chave que ainda jogam.
  const vacancies =
    formation.team_size - team.members.filter((m) => !m.left).length;
  const candidates = formation.teams.filter(
    (other) =>
      other.id !== team.id &&
      other.seed != null &&
      !other.withdrawn &&
      other.members.some((m) => !m.left),
  );
  if (inPlay && vacancies > 0 && candidates.length > 0) {
    items.push({
      label: t("merge.open"),
      onSelect: () => setDialog("merge"),
    });
  }
  if (inPlay) {
    items.push({
      label: t("withdraw.open"),
      destructive: true,
      confirm: { question: t("withdraw.confirm", { name }) },
      onSelect: () =>
        withdraw.run(
          () =>
            api.POST(
              "/tenants/{slug}/tournaments/{tournament}/teams/{team}/withdrawal",
              { params },
            ),
          done,
        ),
    });
  }
  if (items.length === 0) return null;

  const modal = { tenant, tournament, team, returnFocusTo: trigger };
  return (
    <div ref={wrapper}>
      <ActionWithNote align="end" error={withdraw.error}>
        <OverflowActions
          items={items}
          pending={withdraw.pending}
          size="sm"
          label={t("teamActions", { name })}
        />
      </ActionWithNote>
      {dialog === "rename" && (
        <RenameTeamModal {...modal} onClose={close} onDone={done} />
      )}
      {dialog === "captain" && (
        <CaptainModal {...modal} onClose={close} onDone={done} />
      )}
      {dialog === "merge" && (
        <MergeTeamsModal
          {...modal}
          candidates={candidates}
          vacancies={vacancies}
          onClose={close}
          onDone={done}
        />
      )}
    </div>
  );
}
