import type { components } from "@/shared/api/schema";
import { perPlayer } from "./veto";

type Schemas = components["schemas"];
type Veto = Schemas["VetoView"];
type VetoEvent = Schemas["VetoEvent"];
type Side = Schemas["Side"];

/** Um passo feito do veto: o número dele na ordem e se foi sorteado pelo fim do tempo. */
export type StepOrder = { order: number; drawn: boolean };

/**
 * Um campeão do draft: o número do passo (`null` nos picks sem vez, às cegas
 * e na janela aberta, em que todos escolhem ao mesmo tempo), se foi sorteado
 * e, quando o capitão escolheu por um colega, o apelido dele.
 */
export type DraftStep = {
  order: number | null;
  drawn: boolean;
  by: string | null;
};

/**
 * A ordem do draft: a de cada ban (na ordem de `bans`) e a de cada pick, por
 * `draftPickKey`.
 */
export type DraftOrder = {
  bans: DraftStep[];
  picks: Record<string, DraftStep>;
};

/**
 * Os passos do histórico que valem (ban, pick e voto), do mais antigo ao mais
 * novo: o desfazer anula o último passo da partida em andamento, e cada
 * partida (o começo abre a 1) começa sem nada para desfazer.
 */
export function liveSteps(history: VetoEvent[]): VetoEvent[] {
  const closed: VetoEvent[] = [];
  let open: VetoEvent[] = [];
  for (const e of history) {
    switch (e.kind) {
      case "begin":
      case "game":
        closed.push(...open);
        open = [];
        break;
      case "ban":
      case "pick":
      case "vote":
        open.push(e);
        break;
      case "undo":
        open.pop();
        break;
      default:
        break;
    }
  }
  return [...closed, ...open];
}

/**
 * A ordem do veto de mapas (modo veto), na ordem de `map_steps`: o passo 1, 2,
 * 3... e se o tempo acabou (o evento do histórico que fez o passo).
 */
export function mapStepOrder(veto: Veto): StepOrder[] {
  const events = liveSteps(veto.history).filter(
    (e) => e.map != null && (e.kind === "ban" || e.kind === "pick"),
  );
  return veto.map_steps.map((s, i) => ({
    order: i + 1,
    drawn:
      events[i]?.map?.slug === s.map.slug ? events[i].timeout === true : false,
  }));
}

/**
 * A chave de um pick em `DraftOrder.picks`: a partida, o lado e, no pick por
 * jogador, o jogador.
 */
export const draftPickKey = (game: number, side: Side, userId?: number) =>
  userId == null ? `${game}:${side}` : `${game}:${side}:${userId}`;

/**
 * A ordem do draft de campeões: bans e picks numerados juntos, na ordem em
 * que foram feitos (os bans, alternados, vêm antes). Os picks só ganham
 * número na ordem alternada; às cegas e na janela aberta, a partida inteira
 * escolhe ao mesmo tempo, e o número diria uma ordem que não houve. No pick
 * por jogador, cada pick de `team_picks` acha o seu evento pela partida, pelo
 * lado, pelo campeão e pelo apelido.
 */
export function draftOrder(veto: Veto): DraftOrder {
  const events = liveSteps(veto.history).filter(
    (e) => e.champion != null && (e.kind === "ban" || e.kind === "pick"),
  );
  const sequential = veto.pick_order === "alternating";
  const numbered = events.map((e, i) => ({ e, order: i + 1 }));
  const banEvents = numbered.filter((x) => x.e.kind === "ban");
  const bans = veto.bans.map((b, i) => {
    const x = banEvents[i];
    const match = x?.e.champion?.slug === b.champion.slug;
    return { order: match ? x.order : null, drawn: b.timeout, by: null };
  });

  const pickEvents = numbered.filter((x) => x.e.kind === "pick");
  const step = (x: (typeof pickEvents)[number]): DraftStep => {
    const { player, actor } = x.e;
    const forMate =
      !veto.nameless && player != null && actor != null && player !== actor;
    return {
      order: sequential ? x.order : null,
      drawn: x.e.timeout,
      by: forMate ? actor : null,
    };
  };
  const gameOf = (e: VetoEvent) => e.pick_game ?? e.game ?? 1;
  const picks: Record<string, DraftStep> = {};

  if (!perPlayer(veto)) {
    for (const x of pickEvents) {
      if (!x.e.side) continue;
      picks[draftPickKey(gameOf(x.e), x.e.side)] = step(x);
    }
    return { bans, picks };
  }

  const used = new Set<number>();
  const find = (game: number, p: Schemas["VetoTeamPick"], byPlayer: boolean) =>
    pickEvents.findIndex(
      (x, i) =>
        !used.has(i) &&
        gameOf(x.e) === game &&
        x.e.side === p.side &&
        x.e.champion?.slug === p.champion.slug &&
        (!byPlayer || x.e.player === p.nickname),
    );
  for (const g of veto.games) {
    for (const p of g.team_picks) {
      let i = find(g.game, p, true);
      if (i < 0) i = find(g.game, p, false);
      if (i < 0) continue;
      used.add(i);
      picks[draftPickKey(g.game, p.side, p.user_id)] = step(pickEvents[i]);
    }
  }
  return { bans, picks };
}
