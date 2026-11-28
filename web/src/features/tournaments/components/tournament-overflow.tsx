import { getCurrentUser } from "@/features/auth/server";
import { loadBracket } from "@/features/matches/server";
import { currentStage, startedStages } from "@/features/stages/lib/stages";
import type { components } from "@/shared/api/schema";
import { hasStarted, registrationOpen } from "../lib/status";
import { getMyTournamentEntry } from "../server";
import {
  TournamentOverflowMenu,
  type Withdrawal,
} from "./tournament-overflow-menu";

type Schemas = components["schemas"];

type Props = {
  tenant: string;
  tournament: Schemas["Tournament"];
  /** Organizer ou owner. */
  organizer: boolean;
  /** O owner, o único que exclui depois de começar. */
  owner: boolean;
};

/** Situações de quem ainda tem série a jogar: desistir muda algo. */
const STILL_PLAYING: Schemas["Situation"][] = [
  "playing",
  "awaiting_stage",
  "stage_check_in_pending",
  "substitute",
];

/** O que quem vê pode deixar no torneio em andamento. */
type Departure = { withdrawal?: Withdrawal; leaveTeam: boolean };

/**
 * Se quem vê pode desistir do torneio em andamento (no duelo, quem ainda
 * joga; no TDM, só o capitão, pelo time inteiro) e, no TDM, sair sozinho do
 * time (menos o último jogador dele na comunidade, que só desiste). Lê "Seus
 * torneios" e a sessão (a mesma busca de "Sua situação", em cache por
 * requisição).
 */
async function departureOf(
  tenant: string,
  tournament: Schemas["Tournament"],
): Promise<Departure> {
  const none = { leaveTeam: false };
  if (tournament.status !== "in_progress" || !tournament.registered) {
    return none;
  }
  const [entry, user] = await Promise.all([
    getMyTournamentEntry(tenant, tournament.slug),
    getCurrentUser(),
  ]);
  if (!entry || !user || !STILL_PLAYING.includes(entry.situation)) {
    return none;
  }
  if (tournament.mode !== "tdm")
    return { withdrawal: { team: null }, leaveTeam: false };
  const team = entry.team;
  if (!team) return none;
  const leaveTeam = team.members.some((m) => m.user_id !== user.id && !m.left);
  return {
    withdrawal: team.captain === user.id ? { team } : undefined,
    leaveTeam,
  };
}

/**
 * O ⋯ do cabeçalho, com o que é raro ou destrutivo e vale agora: desfazer o
 * próprio check-in, cancelar a própria inscrição, sair do time ou da reserva e
 * desistir do torneio em andamento (no TDM, o capitão pelo time) e, para a organização, criar
 * outro torneio a partir deste (o Modal da criação, com ele em "Começar de"), o
 * histórico (a Auditoria da comunidade filtrada por ele), fechar o check-in, voltar para rascunho, desfazer o início (com a conta dos resultados
 * que ele apaga, lida da chave; com várias fases, apaga todas) e, na fase 2 em
 * diante sem nada jogado, só o início dela e excluir (antes de começar, a organização;
 * depois, só o owner). Sem nada, não aparece.
 */
export async function TournamentOverflow({
  tenant,
  tournament,
  organizer,
  owner,
}: Props) {
  const { status, registered, checked_in: checkedIn } = tournament;
  const started = hasStarted(status);
  const flags = {
    undoCheckIn: status === "check_in" && registered && checkedIn,
    withdrawRegistration: registrationOpen(status) && registered,
    closeCheckIn: organizer && status === "check_in",
    canDelete: started ? owner : organizer,
  };
  // Junto com a chave da organização, abaixo.
  const pendingDeparture = departureOf(tenant, tournament);
  let undoStart:
    | { results: number; hasCheckIn: boolean; several: boolean }
    | undefined;
  let undoStage: number | undefined;
  if (organizer && status === "in_progress") {
    // A mesma busca da aba da chave (cache por requisição): a fase atual.
    const loaded = await loadBracket(tenant, tournament.slug);
    const results = loaded.kind === "ok" ? loaded.data.results : 0;
    undoStart = {
      results,
      hasCheckIn: tournament.check_in,
      several: startedStages(tournament).length > 1,
    };
    // Desfazer só o início da fase 2 em diante, e só sem nada jogado nela.
    const current = currentStage(tournament);
    if (
      current.number > 1 &&
      current.status === "in_progress" &&
      results === 0
    ) {
      undoStage = current.number;
    }
  }
  const { withdrawal, leaveTeam } = await pendingDeparture;
  // O reserva do TDM em andamento sai da reserva (e do torneio).
  const entry =
    status === "in_progress" && tournament.mode === "tdm" && registered
      ? await getMyTournamentEntry(tenant, tournament.slug)
      : undefined;
  const leaveReserve =
    entry?.situation === "reserve"
      ? {
          canReturn:
            tournament.reserve_signup && tournament.admission === "open",
        }
      : undefined;
  if (
    !organizer &&
    !undoStart &&
    !withdrawal &&
    !leaveTeam &&
    !leaveReserve &&
    !Object.values(flags).some(Boolean)
  ) {
    return null;
  }

  return (
    <TournamentOverflowMenu
      tenant={tenant}
      slug={tournament.slug}
      copySource={organizer ? tournament : undefined}
      unpublish={
        organizer && status === "registration"
          ? tournament.participants
          : undefined
      }
      undoStart={undoStart}
      undoStage={undoStage}
      withdrawal={withdrawal}
      leaveTeam={leaveTeam}
      leaveReserve={leaveReserve}
      inviteOnly={tournament.admission === "invite_only"}
      status={status}
      countsForRating={tournament.counts_for_rating}
      {...flags}
    />
  );
}
