import { getCurrentUser } from "@/features/auth/server";
import { hasStarted, isFinished } from "@/features/tournaments/lib/status";
import { loadTournament } from "@/features/tournaments/server";
import { apiErrorMessage } from "@/shared/api/errors";
import type { components } from "@/shared/api/schema";
import { serverApi } from "@/shared/api/server";
import { Notice } from "@/shared/ui/notice";
import { checkInShown } from "../lib/formation";
import { getFormation } from "../server";
import { AddReserveButton, type ReserveCandidate } from "./add-reserve-button";
import { PlayerActions } from "./player-actions";
import { RenameTeamButton } from "./rename-team-button";
import type { Candidate } from "./substitution-modal";
import { TeamActions } from "./team-actions";
import { TeamList } from "./team-list";

type Props = { tenant: string; slug: string };
type Team = components["schemas"]["Team"];
type TeamMember = components["schemas"]["TeamMember"];

/**
 * Os times e os reservas do TDM, só para ler: quem joga, antes e depois de
 * iniciar, e a organização depois de iniciar. A formação não muda mais, mas o
 * capitão tem "Renomear" no próprio time e a organização, o ⋯ de cada time
 * (renomear, trocar o capitão e, em andamento, juntar com outro time e
 * marcar a desistência) e, em
 * andamento, o de cada jogador (substituir, também por quem está em outro
 * time, e tirar do time). Quem saiu do
 * torneio não aparece. Ao lado dos reservas, "Adicionar reserva". Fica em
 * `<Suspense>`.
 */
export async function TeamsSection({ tenant, slug }: Props) {
  const loaded = await loadTournament(tenant, slug);
  if (loaded.kind !== "ok") return null;

  const { me, tournament } = loaded;
  const { status } = tournament;
  const organizer = me.role !== "player";
  const inProgress = status === "in_progress";
  const [formation, user, members] = await Promise.all([
    getFormation(tenant, slug),
    getCurrentUser(),
    organizer && inProgress ? activeMembers(tenant) : [],
  ]);
  if (!formation) {
    return <Notice kind="error">{await apiErrorMessage("internal")}</Notice>;
  }

  const editable = !isFinished(status);
  // Os inscritos, com quem saiu do torneio: nenhum entra como "outro membro".
  const playing = new Set([
    ...formation.teams.flatMap((team) => team.members.map((m) => m.user_id)),
    ...formation.reserves.map((p) => p.user_id),
    ...formation.dropped.map((p) => p.user_id),
  ]);
  const reserves: Candidate[] = formation.reserves
    .filter((p) => !p.left)
    .map((p) => ({ userId: p.user_id, nickname: p.nickname }));
  const others: Candidate[] = members
    .filter((m) => !playing.has(m.user_id))
    .map((m) => ({ userId: m.user_id, nickname: m.nickname }));
  // Quem pode virar reserva: os mesmos membros de fora e quem saiu do torneio
  // (continuando na comunidade), em ordem de apelido.
  const reserveCandidates: ReserveCandidate[] = [
    ...others.map((c) => ({ ...c, dropped: false })),
    ...formation.dropped
      .filter((p) => !p.left)
      .map((p) => ({ userId: p.user_id, nickname: p.nickname, dropped: true })),
  ].toSorted((a, b) => a.nickname.localeCompare(b.nickname));

  const inPlay = (team: Team) =>
    inProgress && team.seed != null && !team.withdrawn;
  const teamActions = (team: Team) => {
    if (organizer) {
      return (
        <TeamActions
          tenant={tenant}
          tournament={slug}
          team={team}
          editable={editable}
          inPlay={inPlay(team)}
          formation={formation}
        />
      );
    }
    // O desistido guarda o capitão de quando desistiu, que pode estar em
    // outro time: renomeia quem é capitão e está no time.
    const captainHere =
      user?.id === team.captain &&
      team.members.some((m) => m.user_id === user.id);
    if (editable && captainHere) {
      return <RenameTeamButton tenant={tenant} tournament={slug} team={team} />;
    }
    return undefined;
  };
  const playerActions = (team: Team, player: TeamMember) =>
    organizer && inPlay(team) ? (
      <PlayerActions
        tenant={tenant}
        tournament={slug}
        team={team}
        player={player}
        reserves={reserves}
        others={others}
        teams={formation.teams}
      />
    ) : undefined;

  return (
    <TeamList
      tenant={tenant}
      tournament={slug}
      formation={formation}
      checkIn={checkInShown(status, formation)}
      started={hasStarted(status)}
      inProgress={inProgress}
      teamActions={teamActions}
      playerActions={playerActions}
      reservesAction={
        organizer && inProgress ? (
          <AddReserveButton
            tenant={tenant}
            tournament={slug}
            candidates={reserveCandidates}
          />
        ) : undefined
      }
    />
  );
}

/** Os membros da comunidade, para quem entra numa substituição. */
async function activeMembers(tenant: string) {
  const api = await serverApi();
  return api
    .GET("/tenants/{slug}/members", { params: { path: { slug: tenant } } })
    .then(({ data }) => data ?? [])
    .catch(() => []);
}
