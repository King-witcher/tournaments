/**
 * Um time da formação gravada em `team.formation_changed` (`changes.teams`):
 * id (nulo no time novo), jogadores e capitão pelo id, e o nome que o time
 * tinha (nos eventos antigos, não vem).
 */
export type FormationTeam = {
  id: number | null;
  members: number[];
  captain: number | null;
  name: string | null;
};

/** O que mudou num time entre a formação de antes e a salva. */
export type TeamDiff =
  | {
      kind: "changed";
      team: FormationTeam;
      joined: number[];
      left: number[];
      /** O capitão novo, se mudou. */
      captain: number | null;
    }
  | { kind: "created"; team: FormationTeam }
  | { kind: "removed"; team: FormationTeam };

const isId = (value: unknown): value is number => typeof value === "number";

/** Os times de um lado da formação, como vieram (o que não é time fica de fora). */
export function formationTeams(raw: unknown): FormationTeam[] {
  if (!Array.isArray(raw)) return [];
  return raw.flatMap((item) => {
    if (item === null || typeof item !== "object") return [];
    const { id, members, captain, name } = item as Record<string, unknown>;
    return [
      {
        id: isId(id) ? id : null,
        members: Array.isArray(members) ? members.filter(isId) : [],
        captain: isId(captain) ? captain : null,
        name: typeof name === "string" && name !== "" ? name : null,
      },
    ];
  });
}

/**
 * Time a time, o que a formação mudou: os que mudaram (quem entrou, quem
 * saiu, o capitão novo), na ordem da salva, depois os novos e os desfeitos.
 */
export function formationDiff(
  before: FormationTeam[],
  after: FormationTeam[],
): TeamDiff[] {
  const changed: TeamDiff[] = [];
  const created: TeamDiff[] = [];
  for (const team of after) {
    const old =
      team.id === null ? undefined : before.find((b) => b.id === team.id);
    if (!old) {
      created.push({ kind: "created", team });
      continue;
    }
    const joined = team.members.filter((m) => !old.members.includes(m));
    const left = old.members.filter((m) => !team.members.includes(m));
    const captain = team.captain !== old.captain ? team.captain : null;
    if (joined.length > 0 || left.length > 0 || captain !== null) {
      changed.push({ kind: "changed", team, joined, left, captain });
    }
  }
  const removed: TeamDiff[] = before
    .filter((b) => !after.some((a) => a.id !== null && a.id === b.id))
    .map((team) => ({ kind: "removed", team }));
  return [...changed, ...created, ...removed];
}

/** Até quantos times a ordem da chave aparece inteira. */
const FULL_ORDER = 8;

/**
 * A ordem da chave nova, com a posição de cada time (1 em diante): inteira
 * até `FULL_ORDER` times; acima, só as posições que mudaram (`partial`).
 */
export function seedingDiff(
  before: unknown,
  after: unknown,
): { partial: boolean; seeds: { position: number; team: number }[] } {
  const from = Array.isArray(before) ? before.filter(isId) : [];
  const to = Array.isArray(after) ? after.filter(isId) : [];
  const seeds = to.map((team, index) => ({ position: index + 1, team }));
  if (seeds.length <= FULL_ORDER) return { partial: false, seeds };
  return {
    partial: true,
    seeds: seeds.filter(({ position, team }) => from[position - 1] !== team),
  };
}
