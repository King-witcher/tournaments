import type { components } from "@/shared/api/schema";

type Schemas = components["schemas"];

/** Um lugar do draft num mapa: o campeão do pick e o que de fato jogou. */
export type ChampionSlot = {
  side: Schemas["Side"];
  /** Nos times, o jogador do pick; `null` no duelo. */
  userId: number | null;
  /** Nos times, o apelido do jogador; no duelo, `null` (o nome é o do lado). */
  nickname: string | null;
  drafted: Schemas["ChampionRef"];
  /** O corrigido pela organização, ou o do draft. */
  played: Schemas["ChampionRef"];
  corrected: boolean;
};

/** A chave de um lugar no formulário. */
export const slotKey = (s: Pick<ChampionSlot, "side" | "userId">) =>
  `${s.side}-${s.userId ?? ""}`;

/**
 * Os campeões que a correção oferece: os do torneio (banidos também: a
 * correção diz o que aconteceu) e os que os lugares já têm, por nome.
 */
export function championOptions(
  champions: Schemas["VetoChampion"][],
  slots: ChampionSlot[],
): Schemas["ChampionRef"][] {
  const all = new Map<string, Schemas["ChampionRef"]>();
  for (const c of champions) all.set(c.slug, { slug: c.slug, name: c.name });
  for (const s of slots) {
    all.set(s.drafted.slug, s.drafted);
    all.set(s.played.slug, s.played);
  }
  return [...all.values()].toSorted((x, y) => x.name.localeCompare(y.name));
}

/** A correção do lugar (`side`, `userId`) no mapa, se há. */
export function playedIn(
  game: Schemas["GameDetail"] | undefined,
  side: Schemas["Side"],
  userId: number | null,
) {
  return game?.champions.find(
    (c) => c.side === side && (c.user_id ?? null) === userId,
  )?.champion;
}

/**
 * Os lugares do draft no mapa (`veto` é o da partida `game.number`): no duelo,
 * o pick de cada lado; nos times, o de cada jogador. Vazio sem draft. São os
 * que a organização corrige (`SetGame.champions`).
 */
export function championSlots(
  veto: Schemas["VetoGame"] | undefined,
  game: Schemas["GameDetail"],
): ChampionSlot[] {
  if (!veto) return [];
  const slot = (
    side: Schemas["Side"],
    userId: number | null,
    nickname: string | null,
    drafted: Schemas["ChampionRef"],
  ): ChampionSlot => {
    const fixed = playedIn(game, side, userId);
    return {
      side,
      userId,
      nickname,
      drafted,
      played: fixed ?? drafted,
      corrected: fixed != null,
    };
  };
  const duel = (["a", "b"] as const).flatMap((side) => {
    const pick = veto[`pick_${side}`];
    return pick ? [slot(side, null, null, pick)] : [];
  });
  // Nos times, os picks vêm na ordem do draft: o lado A primeiro, como na tela.
  const teams = veto.team_picks
    .map((p) => slot(p.side, p.user_id, p.nickname, p.champion))
    .toSorted((x, y) => x.side.localeCompare(y.side));
  return [...duel, ...teams];
}
