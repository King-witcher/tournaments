"use client";

import { useTranslations } from "next-intl";
import { type RefObject, useState } from "react";

import { shownNickname } from "@/features/members/lib/nickname";
import { api } from "@/shared/api/client";
import type { components } from "@/shared/api/schema";
import { useApiAction } from "@/shared/api/use-api-action";
import { FormModal } from "@/shared/ui/form-modal";
import { RadioGroup } from "@/shared/ui/radio-group";
import { useTeamName } from "../hooks/use-team-name";

type Schemas = components["schemas"];
type Destination = Schemas["RemovalDestination"];

type Props = {
  tenant: string;
  tournament: string;
  team: Schemas["Team"];
  player: Schemas["TeamMember"];
  returnFocusTo?: RefObject<HTMLElement | null>;
  onClose: () => void;
  onDone: () => void;
};

/**
 * "Tirar do time", para a organização com o torneio em andamento: o jogador
 * sai sem substituto e o time segue desfalcado. A organização escolhe se ele
 * fica de reserva (o padrão, que se desfaz numa substituição) ou sai do
 * torneio; embaixo da escolha, o que ela faz. Primário `danger`: o time
 * perde um jogador.
 */
export function RemovePlayerModal({
  tenant,
  tournament,
  team,
  player,
  returnFocusTo,
  onClose,
  onDone,
}: Props) {
  const t = useTranslations("Team.remove");
  const tMember = useTranslations("Member");
  const teamName = useTeamName();
  const { run, pending, error } = useApiAction();
  const [destination, setDestination] = useState<Destination>("reserve");
  const name = shownNickname(player.nickname, tMember("deletedAccount"));
  // Quem fica jogando: os da comunidade, sem ele.
  const count = team.members.filter(
    (m) => !m.left && m.user_id !== player.user_id,
  ).length;

  return (
    <FormModal
      title={t("title", { name })}
      submitLabel={t("submit")}
      destructive
      pending={pending}
      error={error}
      returnFocusTo={returnFocusTo}
      onClose={onClose}
      onSubmit={() =>
        run(
          () =>
            api.POST(
              "/tenants/{slug}/tournaments/{tournament}/teams/{team}/removal",
              {
                params: { path: { slug: tenant, tournament, team: team.id } },
                body: { player: player.user_id, destination },
              },
            ),
          onDone,
        )
      }
    >
      <p>{t("effect", { team: teamName(team), count })}</p>
      <RadioGroup
        legendText={t("destination", { name })}
        value={destination}
        onChange={setDestination}
        helperText={t(
          destination === "reserve" ? "reserveHint" : "droppedHint",
        )}
        options={[
          { value: "reserve", label: t("reserve") },
          { value: "dropped", label: t("dropped") },
        ]}
      />
    </FormModal>
  );
}
