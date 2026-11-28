"use client";

import { useTranslations } from "next-intl";
import { type RefObject, useState } from "react";

import { shownNickname } from "@/features/members/lib/nickname";
import { api } from "@/shared/api/client";
import type { components } from "@/shared/api/schema";
import { useApiAction } from "@/shared/api/use-api-action";
import { CheckboxGroup } from "@/shared/ui/checkbox-group";
import { FormModal } from "@/shared/ui/form-modal";
import { Select } from "@/shared/ui/select";
import { useTeamName } from "../hooks/use-team-name";

type Team = components["schemas"]["Team"];

type Props = {
  tenant: string;
  tournament: string;
  /** O time que fica na chave e recebe os jogadores (o do ⋯). */
  team: Team;
  /** Os outros times da chave que não desistiram, com alguém na comunidade. */
  candidates: Team[];
  /** As vagas do time: o tamanho menos os jogadores na comunidade. */
  vacancies: number;
  returnFocusTo?: RefObject<HTMLElement | null>;
  onClose: () => void;
  onDone: () => void;
};

/**
 * "Juntar com outro time", para a organização com o torneio em andamento:
 * escolhe o outro time (`Select`) e quem dele vem (`CheckboxGroup`, já
 * marcado até as vagas, na ordem do time, capitão primeiro); cheias as
 * vagas, as outras caixas ficam desabilitadas até desmarcar uma. O outro
 * time desiste na mesma ação, e o corpo diz o que acontece com ele. Primário
 * `danger`: a desistência não se desfaz.
 */
export function MergeTeamsModal({
  tenant,
  tournament,
  team,
  candidates,
  vacancies,
  returnFocusTo,
  onClose,
  onDone,
}: Props) {
  const t = useTranslations("Team.merge");
  const tMember = useTranslations("Member");
  const teamName = useTeamName();
  const { run, pending, error } = useApiAction();
  const only = candidates.length === 1 ? candidates[0] : undefined;
  const [from, setFrom] = useState(only ? String(only.id) : "");
  const [chosen, setChosen] = useState<string[]>(
    only ? preselected(only, vacancies) : [],
  );
  const other = candidates.find((c) => String(c.id) === from);
  const name = teamName(team);

  const pick = (value: string) => {
    setFrom(value);
    const next = candidates.find((c) => String(c.id) === value);
    setChosen(next ? preselected(next, vacancies) : []);
  };

  return (
    <FormModal
      title={t("title", { name })}
      submitLabel={t("submit")}
      destructive
      pending={pending}
      submitDisabled={!other || chosen.length === 0}
      error={error}
      returnFocusTo={returnFocusTo}
      onClose={onClose}
      onSubmit={() =>
        run(
          () =>
            api.POST(
              "/tenants/{slug}/tournaments/{tournament}/teams/{team}/merge",
              {
                params: { path: { slug: tenant, tournament, team: team.id } },
                body: { from: Number(from), players: chosen.map(Number) },
              },
            ),
          onDone,
        )
      }
    >
      <Select
        labelText={t("team")}
        value={from}
        onChange={(event) => pick(event.target.value)}
      >
        {!only && <option value="">{t("choose")}</option>}
        {candidates.map((c) => (
          <option key={c.id} value={c.id}>
            {teamName(c)}
          </option>
        ))}
      </Select>
      {other && (
        <>
          <p>{t("effect", { other: teamName(other) })}</p>
          <CheckboxGroup
            legendText={t("players", { name, count: vacancies })}
            value={chosen}
            onChange={setChosen}
            options={other.members
              .filter((m) => !m.left)
              .map((m) => {
                const value = String(m.user_id);
                return {
                  value,
                  label: shownNickname(m.nickname, tMember("deletedAccount")),
                  disabled:
                    chosen.length >= vacancies && !chosen.includes(value),
                };
              })}
          />
        </>
      )}
    </FormModal>
  );
}

/** Os primeiros jogadores de `team` na comunidade, até as vagas. */
function preselected(team: Team, vacancies: number): string[] {
  return team.members
    .filter((m) => !m.left)
    .slice(0, vacancies)
    .map((m) => String(m.user_id));
}
