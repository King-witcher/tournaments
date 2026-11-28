import { JoinReserveButton } from "@/features/teams/components/join-reserve-button";
import { registrationOpen } from "@/features/tournaments/lib/status";
import { getMyTournamentEntry } from "@/features/tournaments/server";
import type { components } from "@/shared/api/schema";
import type { ButtonKind } from "@/shared/ui/button";
import { CheckInButton } from "./check-in-button";
import { RegistrationButton } from "./registration-button";

type Tournament = components["schemas"]["Tournament"];

type Props = {
  tenant: string;
  tournament: Tournament;
  kind: ButtonKind;
};

/**
 * O que quem vê faz agora com a própria participação, no cabeçalho:
 * inscrever-se (inscrição aberta até o início, sem ser só por link, com vaga),
 * fazer o check-in (check-in aberto, inscrito, ainda não fez) ou, no TDM em
 * andamento, entrar como reserva (`reserveOpen`). O motivo de não poder (só
 * por link, lotado) fica em "Sua situação".
 */
export async function ParticipationAction({ tenant, tournament, kind }: Props) {
  const { status, registered, slug } = tournament;
  if (
    registrationOpen(status) &&
    !registered &&
    tournament.admission === "open" &&
    tournament.participants < tournament.max_participants
  ) {
    return <RegistrationButton tenant={tenant} slug={slug} kind={kind} />;
  }
  if (status === "check_in" && registered && !tournament.checked_in) {
    return <CheckInButton tenant={tenant} slug={slug} kind={kind} />;
  }
  if (await reserveOpen(tenant, tournament)) {
    return <JoinReserveButton tenant={tenant} slug={slug} kind={kind} />;
  }
  return null;
}

/**
 * No TDM em andamento, com a entrada de reservas ligada e a inscrição aberta:
 * quem vê está fora do torneio ou saiu dele. A situação vem de "Seus
 * torneios" (a mesma busca de "Sua situação", em cache por requisição).
 */
async function reserveOpen(tenant: string, tournament: Tournament) {
  if (
    tournament.status !== "in_progress" ||
    tournament.mode !== "tdm" ||
    !tournament.reserve_signup ||
    tournament.admission !== "open"
  ) {
    return false;
  }
  if (!tournament.registered) return true;
  const entry = await getMyTournamentEntry(tenant, tournament.slug);
  return entry?.situation === "dropped";
}
