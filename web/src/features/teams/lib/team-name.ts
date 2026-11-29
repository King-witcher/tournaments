import { shownNickname } from "@/features/members/lib/nickname";
import type { components } from "@/shared/api/schema";

type Team = components["schemas"]["Team"];
type TeamMember = components["schemas"]["TeamMember"];

/** Os textos traduzidos de que o nome de um time precisa. */
export type TeamNameTexts = {
  /** `Member.deletedAccount`: no lugar do apelido de conta excluída. */
  deleted: string;
  /** `Team.teamOf`: "Time de {capitão}", para o time sem nome. */
  teamOf: (captain: string) => string;
};

/**
 * O jogador de um time de um só (todo time do duelo, `solo`); `null` nos
 * outros, também no time do TDM que ficou com um jogador.
 */
export function soloMember(team: Team): TeamMember | null {
  return team.solo ? (team.members[0] ?? null) : null;
}

/**
 * O capitão entre os jogadores do time (sem ele, o primeiro). No desistido, o
 * capitão pode não ser mais do time: o nome sai de `former_captain`.
 */
export function captainOf(team: Team): TeamMember | undefined {
  return (
    team.members.find((m) => m.user_id === team.captain) ?? team.members[0]
  );
}

/**
 * Nenhum jogador do time continua na comunidade ("saiu", no duelo). O time
 * desistido sem jogadores (deu todos a outros times) não conta: desistiu.
 */
export function teamLeft(team: Team): boolean {
  return team.members.length > 0 && team.members.every((m) => m.left);
}

/**
 * O nome exibido de um lado da partida, em toda tela: o nome do time; sem
 * nome, no duelo (`solo`), o apelido do jogador, com "Conta excluída"
 * para a conta excluída; sem nome no TDM, "Time de {capitão}"
 * (no time desistido, o capitão de quando desistiu, `former_captain`, mesmo
 * que ele tenha ido para outro time: o nome não muda mais).
 */
export function teamName(team: Team, texts: TeamNameTexts): string {
  if (team.name) return team.name;
  const nickname = shownNickname(
    team.former_captain ?? captainOf(team)?.nickname ?? "",
    texts.deleted,
  );
  return soloMember(team) ? nickname : texts.teamOf(nickname);
}
