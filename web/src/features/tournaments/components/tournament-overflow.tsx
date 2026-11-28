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

/**
 * Se quem vê pode desistir do torneio em andamento: no duelo, quem ainda
 * joga; no TDM, só o capitão, pelo time inteiro. Lê "Seus torneios" e a sessão
 * (a mesma busca de "Sua situação", em cache por requisição).
 */
async function withdrawalOf(
  tenant: string,
  tournament: Schemas["Tournament"],
): Promise<Withdrawal | undefined> {
  if (tournament.status !== "in_progress" || !tournament.registered) {
    return undefined;
  }
  const [entry, user] = await Promise.all([
    getMyTournamentEntry(tenant, tournament.slug),
    getCurrentUser(),
  ]);
  if (!entry || !user || !STILL_PLAYING.includes(entry.situation)) {
    return undefined;
  }
  if (tournament.mode !== "tdm") return { team: null };
  if (!entry.team || entry.team.captain !== user.id) return undefined;
  return { team: entry.team };
}

/**
 * O ⋯ do cabeçalho, com o que é raro ou destrutivo e vale agora: desfazer o
 * próprio check-in, cancelar a própria inscrição, desistir do torneio em
 * andamento (no TDM, o capitão pelo time) e, para a organização, criar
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
  const pendingWithdrawal = withdrawalOf(tenant, tournament);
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
  const withdrawal = await pendingWithdrawal;
  if (
    !organizer &&
    !undoStart &&
    !withdrawal &&
    !Object.values(flags).some(Boolean)
  ) {
    return null;
  }

  return (
    <TournamentOverflowMenu
      tenant={tenant}
      slug={tournament.slug}
      copySource={organizer ? tournament : undefined}
      history={organizer}
      unpublish={
        organizer && status === "registration"
          ? tournament.participants
          : undefined
      }
      undoStart={undoStart}
      undoStage={undoStage}
      withdrawal={withdrawal}
      inviteOnly={tournament.admission === "invite_only"}
      status={status}
      countsForRating={tournament.counts_for_rating}
      {...flags}
    />
  );
}
