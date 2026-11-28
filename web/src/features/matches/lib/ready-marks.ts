import type { components } from "@/shared/api/schema";

type Schemas = components["schemas"];

/** Quem está pronto e desde quando: o apelido (`null` sem quem agiu) e a hora. */
export type ReadyMark = { actor: string | null; at: string };

/**
 * Quem está pronto em cada lado, pelo histórico do veto: vale o último
 * "Pronto" ou "Não estou mais pronto" de cada um (o lado e o apelido), e fica
 * quem terminou pronto, do que marcou primeiro.
 */
export function readyMarks(
  history: Schemas["VetoEvent"][],
): Record<Schemas["Side"], ReadyMark[]> {
  const last = new Map<string, Schemas["VetoEvent"]>();
  for (const e of history) {
    if ((e.kind !== "ready" && e.kind !== "unready") || !e.side) continue;
    last.set(`${e.side}:${e.actor ?? ""}`, e);
  }
  const out: Record<Schemas["Side"], ReadyMark[]> = { a: [], b: [] };
  for (const e of last.values()) {
    if (e.kind === "ready" && e.side) {
      out[e.side].push({ actor: e.actor ?? null, at: e.at });
    }
  }
  for (const list of Object.values(out)) {
    list.sort((x, y) => Date.parse(x.at) - Date.parse(y.at));
  }
  return out;
}
