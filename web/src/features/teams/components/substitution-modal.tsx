"use client";

import { useTranslations } from "next-intl";
import { type RefObject, useState } from "react";

import { shownNickname } from "@/features/members/lib/nickname";
import { api } from "@/shared/api/client";
import type { components } from "@/shared/api/schema";
import { useApiAction } from "@/shared/api/use-api-action";
import { FormModal } from "@/shared/ui/form-modal";
import { Select } from "@/shared/ui/select";
import { useTeamName } from "../hooks/use-team-name";

type Team = components["schemas"]["Team"];

/** Quem pode entrar no time. */
export type Candidate = { userId: number; nickname: string };

/** Quem pode vir de outro time da chave, com o time de onde sai. */
type FromTeam = Candidate & {
  team: string;
  /** Quantos ficam no time de origem que não desistiu; desistido: `null`. */
  remaining: number | null;
};

type Props = {
  tenant: string;
  tournament: string;
  team: Team;
  /** Quem sai: o jogador do ⋯ que abriu (mesmo quem saiu da comunidade). */
  out: components["schemas"]["TeamMember"];
  /** Os reservas que continuam na comunidade, na ordem de inscrição. */
  reserves: Candidate[];
  /** Membros ativos da comunidade que não estão inscritos. */
  others: Candidate[];
  /** Os times da formação: os outros da chave dão quem pode vir. */
  teams: Team[];
  returnFocusTo?: RefObject<HTMLElement | null>;
  onClose: () => void;
  onDone: () => void;
};

/**
 * "Substituir {jogador}", para a organização com o torneio em andamento,
 * aberto pelo ⋯ do jogador que sai: quem entra (um reserva, um jogador de
 * outro time da chave ou outro membro ativo, em grupos separados). Vale a
 * partir da próxima partida enviada; quem sai fica de reserva. Quem vem de
 * um time que não desistiu deixa esse time desfalcado: o `warn` do campo diz
 * com quantos ele fica (o Carbon põe o aviso no campo para o que é aceito mas
 * merece atenção). O último jogador na comunidade de um time que não
 * desistiu não aparece: o caso é juntar os times.
 */
export function SubstitutionModal({
  tenant,
  tournament,
  team,
  out,
  reserves,
  others,
  teams,
  returnFocusTo,
  onClose,
  onDone,
}: Props) {
  const t = useTranslations("Team.substitute");
  const tMember = useTranslations("Member");
  const teamName = useTeamName();
  const { run, pending, error } = useApiAction();
  const [enter, setEnter] = useState("");
  const fromTeams = otherTeamPlayers(teams, team.id, teamName);
  const none =
    reserves.length === 0 && others.length === 0 && fromTeams.length === 0;
  const name = shownNickname(out.nickname, tMember("deletedAccount"));
  const nickname = (c: Candidate) =>
    shownNickname(c.nickname, tMember("deletedAccount"));
  const option = (c: Candidate) => (
    <option key={c.userId} value={c.userId}>
      {nickname(c)}
    </option>
  );
  const chosen = fromTeams.find((c) => String(c.userId) === enter);

  return (
    <FormModal
      title={t("title", { name })}
      submitLabel={t("submit")}
      pending={pending}
      submitDisabled={none || enter === ""}
      error={error}
      returnFocusTo={returnFocusTo}
      onClose={onClose}
      onSubmit={() =>
        run(
          () =>
            api.POST(
              "/tenants/{slug}/tournaments/{tournament}/teams/{team}/substitution",
              {
                params: { path: { slug: tenant, tournament, team: team.id } },
                body: { out: out.user_id, in: Number(enter) },
              },
            ),
          onDone,
        )
      }
    >
      <p>{t("hint", { name })}</p>
      {none ? (
        <p>{t("noCandidates")}</p>
      ) : (
        <Select
          labelText={t("in")}
          value={enter}
          onChange={(event) => setEnter(event.target.value)}
          warn={chosen?.remaining != null}
          warnText={
            chosen?.remaining != null &&
            t("leavesShort", { team: chosen.team, count: chosen.remaining })
          }
        >
          <option value="">{t("choose")}</option>
          {reserves.length > 0 && (
            <optgroup label={t("reserves")}>{reserves.map(option)}</optgroup>
          )}
          {fromTeams.length > 0 && (
            <optgroup label={t("otherTeams")}>
              {fromTeams.map((c) => (
                <option key={c.userId} value={c.userId}>
                  {t("fromTeam", { name: nickname(c), team: c.team })}
                </option>
              ))}
            </optgroup>
          )}
          {others.length > 0 && (
            <optgroup label={t("members")}>{others.map(option)}</optgroup>
          )}
        </Select>
      )}
    </FormModal>
  );
}

/**
 * Os jogadores na comunidade dos outros times da chave (`except` é este), na
 * ordem da chave: de um time que não desistiu, só enquanto sobra outro na
 * comunidade.
 */
function otherTeamPlayers(
  teams: Team[],
  except: number,
  teamName: (team: Team) => string,
): FromTeam[] {
  return teams
    .filter((other) => other.id !== except && other.seed != null)
    .flatMap((other) => {
      const active = other.members.filter((m) => !m.left);
      if (!other.withdrawn && active.length < 2) return [];
      const team = teamName(other);
      const remaining = other.withdrawn ? null : active.length - 1;
      return active.map((m) => ({
        userId: m.user_id,
        nickname: m.nickname,
        team,
        remaining,
      }));
    });
}
