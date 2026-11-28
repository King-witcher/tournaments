"use client";

import { useTranslations } from "next-intl";
import { useState } from "react";

import { shownNickname } from "@/features/members/lib/nickname";
import { useRouter } from "@/i18n/navigation";
import type { components } from "@/shared/api/schema";
import { useMenuTrigger } from "@/shared/hooks/use-menu-trigger";
import { focusIfLost } from "@/shared/lib/focus";
import {
  type OverflowAction,
  OverflowActions,
} from "@/shared/ui/overflow-actions";
import { teamBlockId } from "../lib/focus";
import { RemovePlayerModal } from "./remove-player-modal";
import { type Candidate, SubstitutionModal } from "./substitution-modal";

type Schemas = components["schemas"];

type Props = {
  tenant: string;
  tournament: string;
  team: Schemas["Team"];
  player: Schemas["TeamMember"];
  /** Para a substituição: os reservas ativos e os membros não inscritos. */
  reserves: Candidate[];
  others: Candidate[];
  /** Os times da formação, de onde também pode vir quem entra. */
  teams: Schemas["Team"][];
};

type Dialog = "substitute" | "remove";

/**
 * O ⋯ de um jogador na seção Times, para a organização com o torneio em
 * andamento (time da chave que não desistiu): "Substituir" e "Tirar do
 * time". Ao último jogador do time na comunidade, só "Substituir": tirá-lo
 * sem ninguém no lugar é a desistência, no ⋯ do time. Depois, a página
 * recarrega e o foco vai para o bloco do time (a linha dele sai de lá).
 */
export function PlayerActions({
  tenant,
  tournament,
  team,
  player,
  reserves,
  others,
  teams,
}: Props) {
  const t = useTranslations("Team");
  const tMember = useTranslations("Member");
  const router = useRouter();
  const { wrapper, trigger } = useMenuTrigger();
  const [dialog, setDialog] = useState<Dialog>();
  const name = shownNickname(player.nickname, tMember("deletedAccount"));
  const lastActive =
    !player.left &&
    !team.members.some((m) => !m.left && m.user_id !== player.user_id);

  const done = () => {
    setDialog(undefined);
    router.refresh();
    focusIfLost(teamBlockId(team.id));
  };
  const close = () => setDialog(undefined);

  const items: OverflowAction[] = [
    { label: t("substitute.open"), onSelect: () => setDialog("substitute") },
  ];
  if (!lastActive) {
    items.push({
      label: t("remove.open"),
      destructive: true,
      onSelect: () => setDialog("remove"),
    });
  }

  const modal = { tenant, tournament, team, returnFocusTo: trigger };
  return (
    <div ref={wrapper}>
      <OverflowActions
        items={items}
        size="sm"
        label={t("playerActions", { name })}
      />
      {dialog === "substitute" && (
        <SubstitutionModal
          {...modal}
          out={player}
          reserves={reserves}
          others={others}
          teams={teams}
          onClose={close}
          onDone={done}
        />
      )}
      {dialog === "remove" && (
        <RemovePlayerModal
          {...modal}
          player={player}
          onClose={close}
          onDone={done}
        />
      )}
    </div>
  );
}
