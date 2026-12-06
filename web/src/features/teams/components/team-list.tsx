import { useTranslations } from "next-intl";
import type { ReactNode } from "react";

import type { components } from "@/shared/api/schema";
import type { Formation } from "../lib/formation";
import { teamPath } from "../lib/team-path";
import { FormationBoard } from "./formation-board";
import { PlayerLine } from "./player-line";
import { ReservesBlock } from "./reserves-block";
import { TeamBlock } from "./team-block";
import { TeamState } from "./team-state";
import { TeamsColumn } from "./teams-column";

type Team = components["schemas"]["Team"];
type TeamMember = components["schemas"]["TeamMember"];

type Props = {
  tenant: string;
  /** Slug do torneio: o nome de cada time leva à página dele. */
  tournament: string;
  formation: Formation;
  /** O check-in aparece e conta (`checkInShown`). */
  checkIn: boolean;
  /** Já começou: o seed antes do nome, sem o que falta nem vaga livre. */
  started: boolean;
  /** Em andamento: o time da chave desfalcado mostra quantos faltam. */
  inProgress?: boolean;
  /** As ações de cada time (o ⋯ da organização, o "Renomear" do capitão). */
  teamActions?: (team: Team) => ReactNode;
  /** O ⋯ de cada jogador (substituir, tirar do time), da organização. */
  playerActions?: (team: Team, player: TeamMember) => ReactNode;
  /** Ao lado do título dos reservas ("Adicionar reserva", da organização em andamento). */
  reservesAction?: ReactNode;
};

/**
 * A formação só para ler: os times (nome, o que falta, jogadores com o capitão
 * marcado e as vagas livres) e os reservas, com o nome do time levando à página
 * dele e o apelido, à da pessoa. Depois de iniciar, a organização tem as ações de cada time e de cada
 * jogador.
 */
export function TeamList({
  tenant,
  tournament,
  formation,
  checkIn,
  started,
  inProgress,
  teamActions,
  playerActions,
  reservesAction,
}: Props) {
  const t = useTranslations("Team.teams");
  const checkedIn = new Set(formation.checked_in);
  const mark = (userId: number) =>
    checkIn ? checkedIn.has(userId) : undefined;

  return (
    <FormationBoard
      teams={
        <TeamsColumn count={formation.teams.length} empty={t("emptyReadOnly")}>
          {formation.teams.map((team) => (
            <TeamBlock
              key={team.id}
              team={team}
              href={teamPath(tenant, tournament, team.id)}
              showSeed={started}
              state={
                <TeamState
                  team={team}
                  formation={formation}
                  checkIn={checkIn}
                  started={started}
                  inProgress={inProgress}
                />
              }
              actions={teamActions?.(team)}
              emptySlots={
                started ? 0 : formation.team_size - team.members.length
              }
            >
              {team.members.map((m) => (
                <PlayerLine
                  key={m.user_id}
                  tenant={tenant}
                  userId={m.user_id}
                  nickname={m.nickname}
                  avatarUrl={m.avatar_url}
                  link
                  captain={m.user_id === team.captain}
                  checkedIn={mark(m.user_id)}
                  left={m.left}
                  actions={playerActions?.(team, m)}
                />
              ))}
            </TeamBlock>
          ))}
        </TeamsColumn>
      }
      reserves={
        <ReservesBlock
          count={formation.reserves.length}
          action={reservesAction}
        >
          {formation.reserves.map((p) => (
            <PlayerLine
              key={p.user_id}
              tenant={tenant}
              userId={p.user_id}
              nickname={p.nickname}
              avatarUrl={p.avatar_url}
              link
              checkedIn={mark(p.user_id)}
              left={p.left}
            />
          ))}
        </ReservesBlock>
      }
    />
  );
}
